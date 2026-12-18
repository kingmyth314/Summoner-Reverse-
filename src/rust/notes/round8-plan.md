# Round 8 of the Rust port: plan (draft, 2026-12-17)

Drafted on 2026-12-17 at the owner's request, after round 7
([Parallel round 7](../../../docs/future/rust-port.md#parallel-round-7-2026-12-16)), and revised the same day after a
review with the advisor. Not launched; it waits for the owner's go.

Sources of the counts:
- Function counts and reach are from round 6's reach survey ([reach-r6.md](reach-r6.md)), Observed on the C++ build
  at e26a2fb. It counts the functions clang emits in each unit. "Never" means no survey scenario called it.
- Which units use the listbox and the window, and the build-branch counts, are Observed by grep (2026-12-17).
- Everything else is **Inferred**.

**Owner's decision before this plan (2026-12-17):** no module's C++ leaves the Rust build one at a time. Every
module's C++ stays linked beside its Rust until the whole port is done; then all of it comes out in one step, after a
full test. The backup of the state before any removal is the tag `cpp-reference-2026-12-17` (on GitHub) and a full
bundle outside the repo. So round 7's retirement lane has no successor, and `--retire` stays a measuring tool.

## What is left after round 7 (Observed counts from reach-r6.md)

| Area | Functions | Never reached | Planned for |
|---|---|---|---|
| Interface: the in-game screens and the VSDK window | 530 | 211 | **round 8** |
| Interface: the menu and side screens | 311 | 254 | round 9; 82% never reached, so its scenarios come first |
| Sound | 203 | 59 | round 9 |
| Rendering (without Direct3D and Glide, which are not carried over) | 634 | 187 | rounds 10-11 |
| Script editor, and the VSDK listbox (its main user) | 195 | 157 | round 12, with the host |
| `summoner.cpp` (`WinMain`, the main loop) | 16 | 7 | round 12: Rust owns the frame |
| The allocators, crash handler, movie stub, small leftovers | 48 | 26 | round 12 |
| Multiplayer | 512 | 502 | stubbed |

Then the host units in `modern/`, the Vulkan renderer, `src/decomp/experimental`, and the one-step removal of the C++
from the Rust build. That is five porting rounds (8 to 12), then the switch. No date.

## Round 8: the scope

**The in-game interface: 15 units, 530 functions, 211 never reached.**

| Lane | Units | Functions | Never reached |
|---|---|---|---|
| 1, window and pickup | `vsdk/window`, `new_pickup` | 61 | 38 |
| 2, interface core | `unnamed_interface_0x411270` (colours, shared drawing, the interface's frame), `unnamed_icam_0x410760` | 72 | 17 |
| 3, HUD | `new_hud` | 61 | 25 |
| 4, dialogue | `unnamed_dialogue_box_0x4d6660`, `unnamed_dialogue_table_0x4feb50`, `new_dialogue` | 62 | 4 |
| 5, inventory | `new_inventory`, `unnamed_item_info_popup_0x418580` | 93 | 58 |
| 6, shops | `new_buysell`, `item_paging` | 50 | 13 |
| 7, status | `new_status` | 53 | 24 |
| 8, skills and spells | `new_skill`, `new_spell` | 78 | 32 |

Why these: they are the screens a player opens during play (the HUD every frame; the inventory, status, skill and
spell screens; talking; shops; picking up). Of the two VSDK interface units round 7 did not take:
- the **window** is used by three game units: `new_pickup` here, `new_assess` and `new_itemtrade` in round 9. So it
  goes with the pickup screen;
- the **listbox** is used by no screen of this round, only by the debug states screen, multiplayer's layout and the
  script editor. It goes to round 12 with the editor.

Neither is a base the other lanes wait for. The menu screens (save and load, options, character select, level select,
credits, the assessment, item trade) and the journal and automaps go to round 9.

**Never-reached functions** (211) get the round-7 treatment: a written reason per function in `coverage.md`, class
(a) only if a scenario reaches it in Rust, class (b) otherwise (difftest and a caught mutant).

## How the screens are checked

Rounds 5 and 6 built the template on three screens (main menu, play menu, help; `mainmenu.md`, `ui_screens.md`):
- **The screen trace** (`[Debug] ScreenTrace`, `tools/screen-trace-diff.mjs`): a per-frame hash of the interface
  state, and with `ScreenTraceDraws` a hash of what was drawn. Round 5 found the state hash alone misses a fault that
  only changes what is drawn, so every lane uses both.
- **`GrTrace`**: the back end's call hash, identical on plain, `--rust` and `--rust-check`.
- **The state trace**: the game must not drift (inventory contents, gold, skill points, the party).
- **Each lane extends the screen state hash to its screen** (the selected item, the scroll position, the page), as
  `ui_screens` did, and shows with a planted fault that the extension sees it.

**Check mode, as rounds 5-7 did it** (Observed in `mainmenu.md`, `ui_screens.md`, `ui_gadget.md`):
- functions that change state are **compared**: the Rust runs on a snapshot of the unit's memory, the snapshot is
  written back, the C++ runs, results and bytes are compared, and the game keeps the C++'s;
- functions that draw are **trace-only**: they are not run twice; the draw hash and `GrTrace` check them across builds;
- so no shared recorder is needed, and no lane waits for another.

**The widget glue** (Observed in `ui_gadget.md`): C++ owns every widget object, and the vtable slots point at glue
forwarders that call the Rust. A Rust screen may call the Rust widget functions directly; where it calls a widget
through its vtable, it goes through the same slots. Each lane writes which it does in its notes.

**The build branches.** The Rust is built only for the 64-bit player build (`experimental`), so each port carries that
build's branches, as earlier modules did (`ai.rs`: K80; `ai_combat.rs`: G229).
- The 15 units have 46 `FIXED_BUILD` sites: the interface core 17, pickup 7, the HUD 5, the dialogue box 5, the rest
  1 to 3 each.
- 12 of the 15 include a header from `src/decomp/experimental/` (the widescreen and hi-res interface wrappers). That
  feature code stays C++ this round and is called through the glue, as `ui_gadget` calls the widescreen wrappers.
- The HUD has 10 `MODERN_BUILD` sites (the host's own forms).

Each lane lists its sites in its notes, each with its bug id or feature key.

**Every-frame units go to scenarios last.** The HUD (lane 3) and the interface core (lane 2) run in every frame of
every scenario, so a fault there changes all of them. They are merged and run on the full set after the other lanes
have passed.

## Step 0: the lead, before and at launch

1. **Docs carry the owner's retirement decision**: `rust-port.md` and `rust-full-port.md` say the C++ stays in the
   Rust build until the end, with the backup tag. In the plan's commit.
2. **Player-path scenarios for every screen of the round**: inventory (open, select, equip, drop), status, skills
   (spend a point), spells (assign), a conversation through to its end, a shop (buy and sell, reached by walking to the
   merchant), picking up an item from the ground. Test saves only.
   - About 8 scenarios. The scenario writer writes them in the first hours, alongside the porters (as in round 7).
     Each must repeat twice on plain before any lane accepts on it.
   - **One player-path scenario per screen is required.** Further runs may open a screen through the harness
     (`talkto`, `shop`, a debug state). Those count toward class (a) with a note, as round 7 did for the debug widget
     window, but no screen is accepted on them alone.
3. **A reach update for the 15 units** on today's scenario set: one `--profile-units` build, run by the game agent
   first. The never-reached count above (211) predates round 7's new scenarios.
4. **The two dual calls owed from round 7** (`StringPool::Add`, `Crc32::update`) against the original, by the game
   agent.

## The agents (15 at most)

| Lane | Agents | Accepted when |
|---|---|---|
| 1-8, the porters | 8 | difftest and mutants; check mode (state functions compared, draw functions trace-only); screen trace (state and draws), `GrTrace` and state trace identical against the settled reference build on step 0.2's scenarios and `ui_screens-menus`; a planted draw fault and a planted state fault caught |
| Scenario writer | 1 | step 0.2's scenarios, then the never-reached functions with a caller that runs (as round 7's 88) |
| Game agent | 1 | steps 0.3 and 0.4, the porters' scenarios twice before the merge, the game slots |
| Spare | up to 5 | a porter whose unit is larger than counted; a second scenario writer if step 0.2 runs late |

**Order at the merge:** the screens (lanes 1 and 4 to 8) first, then the interface core and the HUD last, on the full
set.

**A rehearsal of the final removal (the lead, at the merge).** The owner's decision keeps every module's C++ in the
Rust build until the end. So that the last step is not a first attempt, the lead builds one extra exe each round with
every module `--retire` can take removed, runs the full scenario set on it against the settled build, and writes down
which modules cannot be removed yet and why. The normal builds stay unchanged.

## Rules carried over and new

- **Carried over:** round 7's rules unchanged: the lock, worktrees, `rs_<module>_*` exports, the notes format, the
  delete rule, no push, no lingering watchers, every never-written read named and settled under `SETTLE_UNINIT` in the
  same change, `#[repr(C)]` and layout asserts for Rust-owned memory, trace comparisons check lengths.
- **New: one player-path scenario per screen** (step 0.2).
- **New: text is compared as drawn.** Several screens format numbers and names into strings before drawing. The draw
  hash covers the string bytes, so a formatting difference (`%d` against `{}`) is a difference.

## Expected time (Inferred)

About 7 hours from launch to verified:
- **Step 0:** about 1.5 hours, mostly the scenarios, which run alongside the agents.
- **The agents:** about 3 hours (about 66 functions each).
- **The scenarios:** about 3 hours on two game slots: about 195 scenarios on three builds, plus the rehearsal exe.

## Questions for the owner

1. **The go for round 8**, with up to 15 agents (10 planned).
2. **The order:** the in-game screens now, the menu screens and sound in round 9, rendering in rounds 10-11, then the
   script editor, the main loop and the host in round 12, then the switch. Agreed?
3. **No new crates.**

Still open from round 7, not blocking: the three 64-bit rounding spots (match the original or not), and the frame
limiter's possible flaw after about 36 minutes (confirm and fix under `FIXED_BUILD`).

## Results (Observed, 2026-12-17)

The full account is on [Parallel round 8](../../../docs/future/rust-port.md#parallel-round-8-2026-12-17). Against
this plan:
- **Ported: 500 functions of the 530.** ui_window 38 (21 not ported, 2 left in C++: its notes), ui_core 71
  (`new_icam_load` stays C++), dialogue 57, status 52; hud 61, inventory 93, shops 50 and skill_spell 78 are whole.
- **Class (a): 456 of 500** ran in Rust in at least one scenario (coverage.md, "Round 8"); every one has a caught
  mutant.
- **The scenarios:** 219 on three builds in about 3 hours (the plan said 3). All 218 that can run alone are
  identical (one after a rerun of a lost settled run); `save_check-load` needs a save from another run. Check mode's
  one logged difference did not repeat in three reruns: a race in the check (the round's page).
- **One player-path scenario per screen:** met for every screen except the shop. It opens by clicking a merchant,
  but only after the harness places the party beside one, because no test save starts near a merchant.
- **The screen trace format 3** (the trace helper, an eleventh agent started by the lead) carried every lane's state
  fault into its own part of the trace. Its first version hashed the pulse phases, which made frame 0 differ between
  two runs; fixed at the merge.
- **The rehearsal exe** (every module `--retire` can take: `khosani_lab`, `phoenix`, `ghost_rider`) linked with
  `unresolved 0`; all 218 scenarios that run alone are identical on it. The other modules cannot be taken out yet: their C++ is
  still called by C++ that has not been ported (`retire.md`).
- **Time:** about 5 hours from launch to verified, not 7.

**The owner's answers (2026-12-17, after the round):** the 64-bit rounding spots stay as they are ("as long as the
game works it should be fine"); the frame limiter's clock-wrap flaw was confirmed in the object code and fixed in the
C++ and the Rust; the shop save beside a merchant was made (`testsaves/spots/shop-lenele-arms-merchant.sav`,
`tools/repro/shop-walkup.txt`).
