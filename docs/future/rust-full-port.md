---
title: The full Rust port (plan)
parent: Projects
nav_order: 6.1
---

# The full Rust port: plan (draft, 2026-12-15)

*2026-12-30:* the plan is carried out: the 64-bit game is Rust alone since 2026-12-24. This page is its history; where things stand: [Current state](../status.md).

{: .important }
**State on 2026-12-24 (Observed unless marked).** The plan below has been running since 2026-12-15 *(its summary said "Nothing on it has
started")*. Rounds 1 to 13 put 103 modules, the game's and the engine's data and the test harness in Rust, 4,899 functions by the rounds' own counts;
in round 13's batch every Rust build played the 416 non-editor scenarios as the C++ reference does, apart from known classes
([round 13](rust-port.md#parallel-round-13-2026-12-21-to-22)). Round 14 put the host in Rust, each part behind `[Debug] RustHost`, and its batch of 421 scenarios
played the same on every Rust build ([round 14](rust-port.md#parallel-round-14-2026-12-22-to-23)). Round 15 (the glue, the stubs, the harness leftovers) made the first exe with none of the game's C++, which
played the 461 recorded scenarios with no fault found in it ([round 15](rust-port.md#parallel-round-15-2026-12-23-to-24)). Its block on the owner's desktop passed the same day. Round 16 is the switch: the 64-bit game is built from Rust alone
([round 16](rust-port.md#round-16-the-switch-2026-12-24)). Four
answers of the owner replaced parts of this page: one removal of all C++ at the end instead of module by module (2026-12-17), and then no removal at all: the C++ stays beside the Rust game with all its builds (2026-12-24), the script
editor ported (2026-12-15), SummonerFix after the switch and incorporated into the game's own code (2026-12-20). The page stays as written,
with notes where it was overtaken; the current order is in [Next](#next).

**Summary:** on 2026-12-15 the owner asked for the whole game to be planned in Rust, after three parallel rounds had
moved 26 modules. This page is that plan, drafted with the advisor. Nothing on it has started, and every rate and size
on it is **Inferred** unless tagged otherwise. In short:
- about a quarter of the game and engine's lines sit in units that are fully or partly in Rust;
- the rest is mostly code that the project's checks cannot yet see: the interface, the level scripts, the renderer,
  the files. Building those checks is the first workstream, before porting those areas;
- the recommendation is to keep the C++ decompilation for good: it is the byte-matched reference and builds the
  shipped, fixed and 32-bit exes. A finished port then means two trees, the C++ reference and a Rust game (an owner
  decision, in the table at the end). *Withdrawn 2026-12-15:* the owner wants the game wholly in Rust (64-bit, OpenGL and Vulkan), with the C++ project
  left as it is; see
  [One code base](#one-code-base-owner-2026-12-15) below;
- the order is: port behind the C ABI with the C++ beside it (as now), make the Rust build the player build, retire
  each module's C++ from that build once it passes a stated bar, then clean up the Rust;
- *2026-12-15, later:* the owner's answers changed the goal and the phases; the current plan is
  [Revised plan](#revised-plan-2026-12-15); the rest of this page is kept as written;
- the remaining porting is about seven to eight more rounds of round 3's size, plus the check-building and the switch. No date.

The earlier assessment ([A Rust port?](rust-port.md)) recommended on 2026-12-12 not to start a full rewrite. That
stands as written there, with an update that points here.

## Where the port stands (Observed, 2026-12-15)

- **Functions:** 979 functions are ported: 24 in the pilot (pfgeom), 24 in the second module (`pathfinding.cpp`), 221
  in round 1, 151 in round 2, 559 in round 3 (the pages above and the ledgers in `src/rust/notes/coverage.md`). The
  decompilation has 7,725 functions written.
- **Units:** 29 of the 259 game and engine source files carry a Rust define, 41,734 of 182,392 lines. That counts
  whole files, as they are now (with the Rust defines' extra lines), and overstates the share. Some files are only partly ported: `pathfinding.cpp` has 24 functions in Rust.
- **Evidence:** 462 of round 3's 559 functions ran in Rust in a scenario with an identical trace (class (a)). The
  other 97 rest on a difftest and a caught mutant only (class (b)). Rounds 1 and 2 have their own ledgers.
- *Update (2026-12-15, after round 4, Observed):* 1,430 functions (451 more in round 4); 45 of the 259 files carry a
  Rust define, 60,783 of 185,563 lines by the same whole-file count; round 4's evidence: 377 of its 451 functions class
  (a), the other 74 class (b) ([Parallel round 4](rust-port.md#parallel-round-4-2026-12-15)). The area table below is
  still the count before round 4.

## What is left, by area (approximate, 2026-12-15)

Whole-file line counts of the 230 files without a Rust define, sorted into areas by name and then by hand. All 230
are compiled and linked into the 64-bit player build (Observed: each has its object in the link map). Whether all of
them can run there was not checked. The "seen" column is Inferred from what the state trace hashes.

| Area | Lines | Seen by today's checks? (Inferred) | Note |
|---|---|---|---|
| Interface: the `new_*` screens, HUD, inventory, dialogue boxes, listbox, window | about 33,000 | barely: the trace hashes game state, not screens | |
| Gameplay not yet ported: character info, spells, avoidance, doors, gameplay, cutscenes, effects, the late bosses | about 28,000 | yes, mostly | round 4 takes about 19,700 of it |
| Engine not yet ported: skeleton, character, effects memory, the other vsdk units | about 16,500 | partly | |
| Rendering above the back ends: scene, level render, `s3d`, lights, bitmaps, fonts | about 17,000 | no | |
| Level scripts and their machinery (`level_script_*`, `level_scripts*`, `script_internal`) | about 15,000 | partly: flags and positions | 39 level files; the Khosani laboratory's is already in Rust |
| The in-game script editor and its dialogs | about 6,300 | no | a development tool of the original |
| Files, parsing, OS, strings, Targa | about 6,300 | at load only | save format must stay bit-exact (hard rule) |
| The OpenGL back end | about 1,600 | no | the default renderer of every rebuilt build, Vulkan's fallback, and the reference the Vulkan renderer is compared with ([Vulkan renderer](vulkan-renderer.md)) |
| The Direct3D and Glide back ends | about 4,300 | no | still selectable with `[Display] Renderer` in the 64-bit build (Observed in `modern/registry.cpp`) |
| Multiplayer (net, PXO chat, lobby, menus) | about 8,700 | no | last, by the owner's priority |
| Sound (DirectSound, streams) | about 3,700 | no | |

Not counted: the modern host and Vulkan renderer (`src/decomp/modern`, about 23,500 lines with the Rust glue) and
SummonerFix. They are this project's own code, not the original's, and stay C++ unless the owner decides otherwise. *(Overtaken: the owner wants them in Rust too, round 14; see below.)*

## Workstream 0: checks for the areas the trace cannot see

A module is only as safe as its check. Gameplay has the state trace, check mode and the soak. The areas below have
nothing equivalent yet, so each needs one before its port starts:

| Area | Check to build | Built on |
|---|---|---|
| Level scripts | script state in the trace: game flags, script variables, which triggers fired, the cutscene queue | `StateTrace`; the 48-level soak |
| Interface | a screen-state hash per frame (current screen, focused widget, list positions, strings drawn), plus captures at fixed frames | agent mode's `capture`; the repeatable runs |
| Rendering | a hash per frame of the calls into the back end (`gr_*`), the same for OpenGL and Vulkan, plus image comparison of captures | the Vulkan renderer's milestone comparisons against OpenGL |
| Files and saves | byte comparison of every save written and every table parsed | the 66 test saves; localize's text dump of round 2 |
| Sound | a log of sound calls (sample, volume, position) per frame | none yet |
| Multiplayer | Unknown: the game is single-instance, so two players need two machines or a change to the host | |

Each check is accepted only if it catches a deliberate fault, as the difftests' mutants do.

## The phases

1. **Port behind the C ABI (now).** Each module gets a Rust form under its define, with the C++ beside it
   (`--rust-check` runs both). Accepted by difftest and mutants, check mode, scenarios and the soak. Areas start only
   once their check exists. Order: the rest of gameplay and engine (rounds 4 to about 6); level scripts; files and
   saves; the interface; rendering; sound; multiplayer last.
2. **The Rust build becomes the player build.** That is the 64-bit `--rust` exe in place of the plain one, at a point
   the owner picks. Recommended: once all of gameplay and the engine are in, and the soak and the test saves pass as
   the C++ build does.
3. **Retire the C++ from the Rust build, module by module.** *(Replaced on 2026-12-17: the owner wants no module's C++ removed before the whole port is done, then all of it in one step; `--retire` is only a rehearsal.)* The bar for a module:
   - every function class (a), or class (b) with a written reason it cannot run (no caller, multiplayer only);
   - check mode 0 differences over the full scenario set;
   - the soak and the test saves as the C++ build;
   - dual calls against Sum.exe for its float functions;
   - the owner's yes.
   Then its glue and `cpp_*` copies go from that build. The C++ stays in `src/decomp` for the shipped, fixed and
   32-bit builds.
4. **Rust owns the frame.** The main loop and entry point move to Rust; the remaining C++ (host, Vulkan) is called
   from Rust.
5. **Idiomatic cleanup.** Real types for the handles, ownership instead of the pools, fewer globals. Each is a
   redesign checked only by behaviour, so it comes after phase 3 for its module, never before.

## Risks (Inferred)

- **Two trees for good.** (*Superseded 2026-12-15* by the owner's one-code-base goal: after the freeze, fixes go to
  Rust only.) After phase 3, a decompilation fix or a `FIXED_BUILD` fix must be made in C++ and in Rust.
  The 308 compiled functions that still do not byte-match are where decompilation errors still hide. Round 3's
  D27201-D27203 were found exactly there, by reading against the original.
- **Memory layout.** Three trace differences are unexplained (round 4 plan, "What round 3 taught"). Every move of
  data into Rust makes layout effects more likely.
- **Unknown fields.** 317 header lines in 65 headers still contain `_unk` (Observed by grep, 2026-12-15). That counts
  lines, not fields, so it does not compare with the 120 fields in 47 headers on [A Rust port?](rust-port.md)
  (2026-12-12). Phase 5 cannot redesign a structure that is not understood.
- **Class (b) debt.** Every round leaves functions that never ran in Rust in the game (97 in round 3). Phase 3 forces
  them to be paid.
- **Unsafe Rust.** Phases 1 to 4 are transliteration, so most of the Rust is `unsafe`, as large as the C++ and no
  safer. The safety gain comes only with phase 5.

## Rate (Inferred, no date)

Round 3 moved sixteen units in about 2.5 hours from launch to verified, with 15 agents: 13,600 code lines, 16,426
whole-file lines before the round (Observed at c1d8f89). Half its porting time was lost to the build lock. The code
left is about 140,700 whole-file lines; without the script editor, the Direct3D and Glide back ends and multiplayer,
about 121,000. That is about seven to eight rounds of round 3's size if every area went as fast as gameplay did. It will not: the interface, rendering and sound need their checks first (workstream 0), and they are
harder to drive with scenarios. The pace is set by the owner's go for each round and by game time, not by the agents.

## Owner decisions (each with a recommended default)

| Decision | Recommended |
|---|---|
| Faithful port or a new engine? | faithful: verified against the original's behaviour, as every round so far |
| Keep the C++ decompilation? | *withdrawn 2026-12-15, see [One code base](#one-code-base-owner-2026-12-15):* yes, for good: it is the byte-matched reference and builds the shipped, fixed and 32-bit exes; so two trees after phase 3 |
| Port the script editor? | no: drop it from the Rust build (it is a development tool; the owner may want it kept) *(answered 2026-12-15: it is ported; round 13)* |
| Port the renderer back ends? | OpenGL yes while it is the default and the reference (or make Vulkan the default first); Direct3D and Glide no |
| Multiplayer | last, as already decided; possibly never in Rust |
| When the Rust build becomes the player build | when gameplay and engine are in and pass the soak and the test saves |
| When to retire a module's C++ from the Rust build | at the bar in phase 3, one module at a time *(replaced 2026-12-17: all at once, at the end)* |
| The modern host and Vulkan renderer in Rust? | not part of this plan; decide after phase 4 (*2026-12-15:* now proposed for the end, see below) |
| How to treat fixes made twice after phase 3 | each fix lands in both trees in the same commit, checked by `--rust-check` while the C++ is still linked |

## One code base (owner, 2026-12-15)

The owner wants the whole game in Rust, so that there is one code base to maintain and debug, not two. Run past the
advisor the same day. Its view, which replaces the "keep the C++ for good" recommendation above (**Inferred** unless
tagged):
- **End state:** Rust is the only code that is built, shipped and fixed. The C++ decompilation is frozen as read-only
  evidence: still byte-matched (the Rust never can be) and buildable, but no longer a player build or a place for fixes.
  A tree nobody edits is not a second code base. Whether it stays in place, moves to an archive folder or tag, or is
  deleted is the owner's choice; the advisor recommends keeping it, as the project's proof.
- **The C++ goes last.** It is the oracle of every check: check mode, the plain-against-Rust traces, the dual calls.
  The chain is Sum.exe, VC6 C++, clang C++, Rust; without the C++ nothing ties the Rust to the original. So phase 1
  (rounds 5 on) and phase 2 do not change; phases 3 to 5 change: phase 3 retires each module's C++ from every built
  product, and once all have gone the C++ is frozen. After that, fixes and features go to Rust only, and the C++ is
  touched only when it is shown wrong against Sum.exe.
- **What is not ported is removed from the game.** Each needs the owner's decision, made knowingly: the Direct3D and
  Glide back ends; OpenGL (today the default renderer, Vulkan's fallback and the reference it is compared with); the
  script editor; multiplayer; and the original-behaviour and fixed-only configurations. Observed (grep of
  `src/rust`, 2026-12-15): the Rust carries only the experimental 64-bit build's forms, with the `FIXED_BUILD`
  branches built in, so the shipped and fixed variants would need switches in the Rust to survive.
- **The scope of "fully":** the modern host and the Vulkan renderer (about 33,500 lines in `src/decomp/modern` with
  the Rust glue, Observed by line count 2026-12-15; *corrected below, in the revised plan:* that count includes AMD's FSR
  headers and the Rust glue) should move too, or debugging
  still crosses a language boundary. They come after the game, checked by captures and the `gr_*` call hash.
  SummonerFix (about 11,700 lines of C with its config app, Observed) is a separate product for the original exe: in
  or out is the owner's call. FFmpeg, Vulkan, Windows, the shaders and the Node tools stay as they are.
- **Caveat:** one code base helps at once; "easier to debug" comes only with phase 5, since until then the Rust is
  unsafe transliteration of the C++.

The phases above are not rewritten until the owner answers the open points: the end state of the C++, what may be
removed, and the scope.

*Owner's answer (later on 2026-12-15), which settles most of the above:*
- "One code base" means the Rust game contains no C++ at all: the game, the engine, the modern host and the Vulkan
  renderer are all rewritten in Rust.
- The C++ project is not moved, frozen or changed. The focus shifts to the Rust rewrite, and the C++ can be picked up
  again later. (So the advisor's "freeze" and "archive or delete" points fall away; the C++ simply stays as it is
  and keeps serving as the reference the checks compare against.)
- The rewrite includes everything done for the C++ project, but only in its 64-bit form: the experimental player
  build's fixes and features, the host's display, keys, brightness, widescreen, movies and agent mode, with the
  OpenGL and Vulkan renderers. Not carried over: the 32-bit and VC6 builds, and the Direct3D and Glide back ends.
- Still open (Unknown): the script editor, multiplayer, and whether SummonerFix (a patch for the original exe) has
  any part in the Rust project.
- *Answered the same day:* the script editor is ported. Multiplayer is probably never ported, unless porting it turns
  out to be an easier way to port other code. SummonerFix is ported too, and eventually merged into the Rust project,
  since everything is being rewritten anyway. *(Owner, 2026-12-20: after the switch, incorporated directly into the game's own code.)*

## Revised plan (2026-12-15)

Drafted with the advisor after the owner's answers. **Inferred** unless tagged.

### End state

One cargo workspace builds the 64-bit exe, with no C++ compiled into it. It holds the game, the engine, the script
editor, the host (display, keys, brightness, registry and ini, movies, agent mode, the repeatable-run harness), the
experimental build's fixes and features, and the OpenGL and Vulkan renderers. Direct3D, Glide and the 32-bit builds
are not carried over; multiplayer is stubbed. The C++ project stays as it is, and its plain 64-bit exe stays the
reference the Rust is checked against.

### What is left besides the game and engine (Observed by line count, 2026-12-15)

| Part | Lines | Where |
|---|---|---|
| Agent mode and the repeatable runs (`StateTrace`, `FixedSeed`, `FixedFrameTime`) | about 2,100 | `modern/agent.cpp`, `modern/repro.cpp` |
| Display, keys, brightness, registry and ini, Bink through FFmpeg, host | about 2,100 | the other six `modern/*.cpp` |
| The Vulkan renderer and its shaders | about 4,700 | `modern/vk_*`, `modern/shaders` (not AMD's FSR headers, 3,932 lines, which stay as shader source) |
| The experimental and fixed features (autosave, cheats, controller, widescreen, game options, hi-res interface, level reverb) | about 2,200 | `src/decomp/experimental`; none of it is in Rust yet |
| SummonerFix and its config app | about 11,700 | `src/summonerfix*`, C |
| The Rust glue (goes away) | about 20,900 | `modern/rust_*.cpp` |

The OpenGL back end (about 1,600 lines) is counted in the area table above. Multiplayer: whether single-player runs
through the network units is **Unknown**; round 5 measures it with `--profile-units`. If it does, those units are the
owner's "unless it is easier" case.

### What changes from the phases above

1. **Checks across two exes.** `--rust-check` compares a module only while its C++ is linked beside it. Before a
   module's C++ leaves the Rust exe, it needs a check that compares the Rust exe with the C++ exe: the state trace,
   save bytes, a screen hash, the `gr_*` call hash, or captures. That check is the retirement bar of phase 3.
2. **The harness first.** Agent mode and the repeatable runs are host code, and every check uses them. They are the
   first host parts ported, proven by identical traces of the same C++ game under the C++ and the Rust harness.
3. **The inversion.** Today the C++ owns `main` and `link-build.mjs` links the Rust in as a static library. At
   some point cargo must build the exe, with the shrinking C++ linked in as a library. This is the largest
   structural risk, so it is tried early, as a spike in a worktree, not at the end.
4. **The host and Vulkan have no Sum.exe original.** Their reference is the C++ host: captures, the call hash and a
   clean Vulkan validation layer.
5. *(Superseded in part on 2026-12-20: the owner wants SummonerFix incorporated directly into the Rust game's code after the switch;
   see "Next".)* **SummonerFix stays a 32-bit DLL** for the original exe, the one exception to "64-bit only". "Merged" means
   shared crates with the Rust host (display, keys, brightness, widescreen), late in the plan. Its C version stays,
   because the dual calls and the hybrid DLL depend on it.
6. **Dependencies.** Vulkan, OpenGL, FFmpeg and Win32 need bindings: either crates (downloads, each needing the
   owner's permission) or hand-written FFI. That is an owner decision; today the crate has no dependencies (Observed,
   `Cargo.toml`).

### Round 5: porting plus pilots

At most 15 agents, with round 4's lock and worktree setup:
- most agents continue porting gameplay and engine, as in round 4;
- one builds the first workstream-0 check: script state in the trace;
- one ports a single interface screen together with a screen-hash check;
- one ports a small host unit (registry and ini) under its define;
- one does the inversion spike: a cargo-built exe whose Rust `main` calls the existing C++;
- the step-0 survey adds the multiplayer reach measurement.

The pilots' results set the order of the later phases. Round 5 needs the owner's go once its plan is written in
`src/rust/notes/round5-plan.md`.

*Results (Observed, 2026-12-15 and 2026-12-16;
[Parallel round 5](rust-port.md#parallel-round-5-2026-12-15)):* the owner gave the go, and all four pilots passed.
- **The inversion spike:** a cargo-built exe whose Rust `main` calls the existing C++ plays a scenario identically to
  `--rust`. That proves the build and link side of the Rust-first layout. The Rust `main` only forwards to `WinMain`,
  so whether Rust can own the frame loop is still Unknown (the spike branch, not merged).
- **The host unit:** `modern/registry.cpp` is in Rust through `windows-sys`, which links through raw-dylib with no
  change to the tooling. Further Win32 host units can use the same crate.
- **The interface screen:** the main menu is in Rust, with a screen trace. A per-frame hash of the interface state is
  not enough: a fault that only changes what is drawn needs the draw hash as well (`ScreenTraceDraws`). Interface
  ports need both.
- **The script check:** `[Debug] StateTraceScripts=1` puts the level scripts' state in the trace, the first
  workstream-0 check.
- **Multiplayer reach:** no. Only 7 of 372 multiplayer functions run in single-player play, so multiplayer stays last
  and needs its own check.
- **Step 0.3:** following the owner's word that the C++ project stays as it is, plain `blend_bone_keys` keeps its
  never-written quaternion and `avoid_add_primitive`'s VC6 rounding is not fixed.

## Before the switch: items to circle back to

*Every row was closed in round 16 (2026-12-24); the last column says how.*

Owner's rule (2026-12-17): anything done only to make the port or its tests easier is listed here, and each is
undone, finished or decided before the project is called done. The lead adds to the list as items appear.

| Item | Since | What must happen before the end |
|---|---|---|
| Every module's C++ is still linked beside its Rust | 2026-12-17 (owner) | taken out in one step after a full test (backup tag `cpp-reference-2026-12-17`) **Closed 2026-12-24:** the Rust game is built by cargo alone (`tools/rust-game.mjs`), with no C++ in it. The owner changed the second half on 2026-12-24: the C++ stays in the repository and all its builds stay buildable. |
| DirectSound is called through small C++ shims (round 9) | 2026-12-17 (owner) | the shims move into Rust as hand-written `#[repr(C)]` method tables when the host is ported (round 14; until 2026-12-20 this said 12); no new crate *(round 14 stage 2, 2026-12-23: the 61 shims' forwarding and every `DsTrace` argument word are Rust; the recorder, the handle table, `ds_lock` and the two writers are still C++, notes `ds_host.md`)* **Closed 2026-12-24:** in Rust since round 15; the C++ shims serve the C++ builds only. |
| A fixed clock for the save screen under repeatable runs (round 9; 64-bit harness only) | 2026-12-17 (owner) | confirm the player build reads the real clock (the override is active only under `[Debug]` repeatable runs); remove it with the harness if the harness leaves the player build **Closed 2026-12-24:** checked in a normal run (2026-12-24, no `Fixed*` key): the frame counter reads `framemode 0`, a save made at 14:34:02 has that time. |
| OpenGL is called through small C++ functions (round 10) | 2026-12-18 (owner) | they move into Rust with the host (round 14; until 2026-12-20 this said 12), as DirectSound's do; the `gl` crate is already approved *(owner, 2026-12-22: `gl` and `ffmpeg-sys-next` are dropped; `windows-sys` and a hand-written FFmpeg table cover them, round 14)* *(round 14 stage 2, 2026-12-23: the 48 shims' forwarding and the pixel format are Rust; the check-mode recorder and `GlTrace`'s C++ writer are still C++, notes `gl_host.md`)* **Closed 2026-12-24:** in Rust since round 15. |
| JPEG screenshots use libjpeg 6b, a C library | 2026-12-19 | replaced in the host round, for example by Windows' GDI+ (in `windows-sys`, no download): the same picture, not the same bytes *(owner, 2026-12-22: ported instead (option A); done in round 14 stage 2, the same bytes: the game's JPEGs are md5-identical to the C library's)* **Closed 2026-12-24:** round 14. |
| Counters that run from the program's start are reset at a load under repeatable runs (round 10; 64-bit harness only) | 2026-12-18 (under the owner's rule above) | confirm the player build never does it; it goes with the harness, as the fixed clock **Closed 2026-12-24:** the reset runs only under `FixedFrameTime` (read in the code; the normal run had `epoch 0` after its load). |
| Files the game writes get the fixed clock's date under repeatable runs (round 11; 64-bit harness only) | 2026-12-19 (the fixed clock's rule) | confirm a save made in normal play has its real date; it goes with the harness **Closed 2026-12-24:** checked in the same normal run: real dates. |
| The multiplayer screens (character select, level select, item trade) are not ported | 2026-12-17 (owner: "left out or pushed to the end") | decide at the end with multiplayer itself (stubbed so far) **Closed 2026-12-24:** decided (owner): not ported. |
| The 64-bit rounding spots (`lobj_raycast_bsp`, `seg2d_intersect`, `ix_sphere_polygon_edge`, `hud_interact_nearest`) | 2026-12-17 (owner: leave them) | nothing, unless a game difference is ever traced to one **Closed 2026-12-24:** nothing traced to one. |
| More rounding spots found in round 10, and constants that clang folds in double: 94 places, the ones that could be seen are fixed (D27610, D27620, D27670) | 2026-12-18 (the same rule) | nothing, as above; the lists: `src/rust/notes/const-fold.md`, `gr3d.md`, `lights.md`, `render_scene.md`, `gr2d.md` **Closed 2026-12-24:** as above. |
| `[Debug] FillAlloc` and `AllocTrace` (round 12): a hook in the allocators of every 64-bit build, active under repeatable runs only | 2026-12-20 (the owner's rule) | decide whether the Rust game keeps them (one load and branch per allocation); otherwise they go with the harness **Closed 2026-12-24:** decided (owner): the test tools stay, off by default. |
| `[Debug] TableImage` and `GlobalsImage` (round 12): hooks after `GameInit` and each level load, off unless set | 2026-12-20 (the owner's rule) | they go with the harness, or stay as a debug check that costs nothing when off **Closed 2026-12-24:** stays, off by default (owner). |
| `[Debug] PlantCrash` (round 12): a deliberate crash at a frame, repeatable runs only | 2026-12-20 (the owner's rule) | goes with the harness; confirm the player build never sets it **Closed 2026-12-24:** stays, off by default (owner); the settings file for players does not name it. |
| The planted-fault keys of the Rust modules (`[Debug] Rust<Module>Fault`, rounds 1 to 14, the host parts' included) | 2026-12-13 onward (the owner's rule) | taken out of the Rust before the switch, with the check-mode glue **Closed 2026-12-24:** taken out of the Rust, with the check-mode glue. |
| Empty protected constructors added to C++ headers under `RUST_<MODULE>` defines (round 12: `vstring.h`, `console.h`, `cmdline.h`, `camera_sequence.h`), for the reference copies | 2026-12-20 | they go with the C++ (the class layout is unchanged; checked by `static_assert`) **Closed 2026-12-24:** taken out with the Rust side of the C++. |
| The script editor's input fix (round 12, 64-bit build): limited to agent mode (`[Debug] Agent=1`) | 2026-12-20 (lead; the owner is asked whether players get it) | the owner decides; *done in Rust too (round 13 stage 1, e0ac693b), with the same gate*. **Owner, 2026-12-21:** the editor is built for all versions; after everything works in Rust, as a feature with its own setting (the gate becomes that setting; for the original exe through SummonerFix, which goes into the game's code after the switch). Testing keeps agent mode until then **Closed 2026-12-24:** unchanged: still limited to agent mode; the setting for players comes after the switch (owner, 2026-12-21). |
| C++ start-up slots that only call a unit's Rust start-up function (round 13; *proved on three units in stage 1*, `RUST_INIT_<UNIT>`; *61 slots after stage 2, 2026-12-22*) | 2026-12-21 (lead) | they go with the C++; the Rust exe then calls the functions itself in the same order **Closed 2026-12-24:** the Rust game calls the functions itself, in the same order (round 15). |
| `[Debug] MultiInstance=1` (2026-12-16; 64-bit build only): skips the single-instance check, so several test folders run at once | 2026-12-16 (the owner's rule; added to this list 2026-12-21) | confirm the player build never sets it; it goes with the harness **Closed 2026-12-24:** stays, 0 by default; the settings file for players does not name it. |
| The data guards of round 13 (`RUST_DATA_<GROUP>_AUTO` / `_HAND` in 177 C++ units; off by default in stage 1, *on by default with `--rust`, `--rust-check` and `--retire` since stage 2, 2026-12-21*) | 2026-12-21 | they go with the C++ **Closed 2026-12-24:** taken out of the C++. |
| The never-written reads of the original that the Rust and the settled build set (`SETTLE_UNINIT` sites, rounds 3 to 12; listed in the module notes) | 2026-12-16 onward | decide whether the Rust keeps the settled value or reproduces the original's behaviour; the settled C++ build goes with the C++ **Closed 2026-12-24:** decided: the Rust keeps the settled values; the settled C++ build stays available (`--define SETTLE_UNINIT`), as all C++ builds do. |
| The C++ that differs from plain under some `RUST_<MODULE>` defines (`RUST_AI_COMBAT`, `RUST_CHARACTER_INSTANCE`, `RUST_SKELETON`, `RUST_CONVERSATION`: zeroed or settled values, AGENTS.md) | 2026-12-14 onward | it goes with the C++; the Rust keeps the settled values **Closed 2026-12-24:** those defines are gone from the C++; the Rust keeps the settled values. |
| The 180 exit destructors are dropped, none re-registered (*with all data on, 172 are gone and the exit writes the same `summoner.cfg`, 2026-12-21*; round 13 stage 1: none changes a file, the screen or a device; `src/rust/notes/round13-exit-destructors.md`) | 2026-12-21 | a behaviour decision: confirm in the final full test that nothing at exit differs **Closed 2026-12-24:** nothing at exit differed in round 15's full run (`summoner.cfg` and the registry dump byte-identical). |
| Round 14's test-only switches and hooks (`[Debug] RustHost`, `RustTraces=2`, `HostTrace`, `MovieTrace`, `MovieSilent`, `DsReadBack`, `--vkvalidate`, `tools/gamma-ramp.ps1`, `traces_b`'s layout constants and their start-up check, `traces_b`'s thread freeze for the dual globals image, the screen trace's one game-state snapshot) and the FFmpeg and Vulkan layout-check programs (owner, 2026-12-22: allowed for testing) | 2026-12-22 | they go with the harness, or stay as checks that cost nothing when off **Closed 2026-12-24:** `RustHost`, `RustTraces`, the layout checks and the dual image are gone; `HostTrace`, `MovieTrace`, `MovieSilent`, `DsReadBack`, `--vkvalidate` and `gamma-ramp.ps1` stay, off by default (owner). |
| libjpeg ported to Rust from the IJG source (round 14, option A; owner 2026-12-22) | 2026-12-22 | the IJG notice is in the docs and the repository's third-party note (AGENTS.md) names it *(2026-12-23: `docs/credits.md` and `host_jpeg/IJG-README` added; `LICENSE` says everything outside `src/decomp/` is MIT and our own work, which `host_jpeg` is not: the owner to decide its wording; owner, 2026-12-23: `LICENSE` now names it as item 2, under the IJG's terms)* **Closed 2026-12-24:** 2026-12-23. |
| The autosave description reads `modern_repro_time` (round 14 features lane; differs from `time()` only under `FixedFrameTime`), and `repro-run.mjs` keeps a scenario's `[Experimental] Autosave` instead of forcing 0 | 2026-12-23 | confirm the player build's autosave carries the real time; it goes with the harness **Closed 2026-12-24:** checked in the normal run: the autosave made at 14:36 is described "2:36 pm". |
| Movies are decoded by FFmpeg's DLLs; a Rust decoder is there behind `[Debug] MovieDecoder=rust` (round 15) | 2026-12-23 | the owner decides after the listening test (0.054% of sound samples differ by 1, the picture is exact); then the default changes and FFmpeg goes **Closed 2026-12-24:** decided (owner): the Rust decoder is the only one in the Rust game; FFmpeg stays for the C++ builds. |
| Multiplayer is a placeholder (`mp_stub.rs`; round 15) | 2026-12-23 (owner) | a message for a player who picks it on the menu (`mp_stub::multiplayer_menu_message()`) **Closed 2026-12-24:** the menu entry opens a message box that says multiplayer is not part of this version. |
| The retired build's name tables are in five formats (`tools/retire-aliases*`; round 15) | 2026-12-24 | one format, or gone with the C++ names **Closed 2026-12-24:** gone: the Rust modules call each other by their own names. |
| Some functions have no `.addr` row in the retired exes, so agent commands with their Sum.exe address fail there (round 15) | 2026-12-24 | restore the rows if a test needs them **Closed 2026-12-24:** rows come from the Rust game's own map (`tools/addr-table.mjs`); a function that the compiler inlined everywhere still has none. |
| The check and trace keys of `[Debug]` (`StateTrace`, `ScreenTrace`, `GrTrace`, `GlTrace`, `DsTrace`, `SoundTrace`, `FileTrace`, `PixTrace`, `TableImage`, `GlobalsImage`, `StartupLists`, `RustHarness`, `RustRecord`, `[Hybrid] Dual`; docs/tools.md) | 2026-12-12 onward | they go with the harness, or stay as debug checks that cost nothing when off: the owner decides at the end **Closed 2026-12-24:** decided (owner): they stay, off by default; `RustHarness`, `RustRecord` and `[Hybrid] Dual` are gone from the Rust game. |

## Next

Round 4 is drafted in `src/rust/notes/round4-plan.md` and waits for the owner's go. Its first steps are the lock and
worktree fixes and a reach survey. The first workstream-0 check, script state in the trace, can run beside it.

*Update (2026-12-15):* round 4 ran and is done ([Parallel round 4](rust-port.md#parallel-round-4-2026-12-15)). Next is
round 5 as defined in the [revised plan](#revised-plan-2026-12-15): its plan file (drafted 2026-12-15: `src/rust/notes/round5-plan.md`, with the crates found for the host work), then the owner's go.

*Update (2026-12-16):* round 5 ran and is done ([Parallel round 5](rust-port.md#parallel-round-5-2026-12-15)). 46 modules
and 1,854 functions are in Rust. Round 6 is not planned yet. The pilots point to these next steps:
- the cargo workspace as the build of the 64-bit exe (the spike);
- more host units through `windows-sys`;
- interface screens with both screen hashes;
- script checks for the level scripts.

*Update (2026-12-16, later):* round 6 and the rounds after it are drafted with the advisor in
`src/rust/notes/round6-plan.md` (not launched). It starts with a serial step 0:
- close round 5's evidence gaps;
- make trace comparisons check lengths;
- add a reference build that settles the original's never-written reads;
- allow more than one game slot;
- survey reach by function;
- merge the spike as a second build path.

The round itself ports the level scripts (7 porters) and runs these pilots:
- the Rust harness;
- three new checks: save bytes, the `gr_*` call hash, sound calls;
- 2 to 4 interface screens;
- the first retirement of a module's C++ from the Rust exe.

After it, about eleven more porting rounds (Inferred) take the rest, each area only once its check exists.

*Update (2026-12-16, afternoon):* round 6 ran and is done ([Parallel round 6](rust-port.md#parallel-round-6-2026-12-16)).
All the level scripts, the test harness and two more interface screens are in Rust: 2,394 functions in 54 modules,
plus the harness. Four of round 6's pilots passed and are now checks: save and table bytes, the back-end call hash,
the sound calls, and the first module whose C++ is removed from the Rust exe (`--retire khosani_lab`). Step 0.6, the
spike as a second build path, was not done and moves to round 7.

*Update (2026-12-17):* round 7 ran and is done ([Parallel round 7](rust-port.md#parallel-round-7-2026-12-16)): "the
rest" of the small units, files, OS and input, and the widget layer, 551 functions in eight modules; 2,945 functions in
62 modules are in Rust, plus the harness. The spike is on `main`. The allocators (`memory.cpp`, `norlsallocpool.cpp`)
stay in C++. About 1,900 functions are left outside multiplayer (src/rust/notes/round7-plan.md), so about three or
four more porting rounds (Inferred).

*Update (2026-12-17, later):* the owner decided that no module's C++ leaves the Rust build one at a time; all of it
comes out in one step when the port is done (backup: the tag `cpp-reference-2026-12-17`). This replaces phase 3's
per-module retirement above. Round 8, the in-game interface screens (530 functions), is drafted in
`src/rust/notes/round8-plan.md`: five porting rounds (8 to 12), then the switch (Inferred).

*Update (2026-12-17, evening):* round 8 is done (500 functions, the in-game screens). Round 9, the menu screens
and sound (417 functions; three multiplayer screens left out), is drafted in `src/rust/notes/round9-plan.md`.

*Update (2026-12-18):* round 9 is done (377 functions, the menu screens and sound). Left: rendering (rounds
10-11), then the script editor and listbox, `summoner.cpp`, the allocators and the host (round 12), then the switch.

*Update (2026-12-18, later):* round 10 is in `src/rust/notes/round10-plan.md`; done the same day (403 functions).

*Update (2026-12-19):* round 11 is in `src/rust/notes/round11-plan.md`, launched the same day: the rest of rendering, and
`game/living_entity.cpp`. **A correction to every plan since round 6:** that file, the characters themselves (5,952 lines),
was never in the function survey the plans were made from, so no round had it. A count of the compiled objects found it, with
up to 462 functions of real logic that still run as C++ in the `--rust` exe (an upper limit: many have no live caller). So
the rounds after 11 are two at least, not one: the rest of the game and the engine, then the host; then the switch. Rendering is split by
what the checks can see: round 10 takes the 488 functions whose results reach the renderer trace, round 11 the 146
below it (the OpenGL back end, the level drawing, the texture files), for which round 10 first builds a check.
**Observed** the same day: the renderer trace can be identical while 12% of the pixels differ, because it records an
animated texture by name and not by frame, and sees nothing the back end computes.

*Update (2026-12-21):* round 12 is done (234 functions: the allocators, tables, path graph loader, object lives, main loop,
console and saves; [Rust port](rust-port.md#parallel-round-12-2026-12-20-to-21)). Next: round 13 (the script editor, the listbox, the data and the
start-up initialisers), round 14 (the host), round 15 (the glue), then the switch.

**What is left, counted (2026-12-19).** Round 11's ledger ([cpp-left.md](../../src/rust/notes/cpp-left.md), `tools/cpp-census.mjs`)
follows the call graph of the `--rust` build instead of comparing sizes. Without round 11's own units, multiplayer, the script
editor, Direct3D and Glide (**Observed**, on commit e0fe820c):

| Answer | Functions | Instructions |
|---|---|---|
| to port | 430 (146 larger bodies, 284 small ones) | 25,476 |
| already ported, only the name remains | 72 | 3,792 |
| dead: nothing the game runs reaches them | 327 | 16,531 |

- The largest parts to port: the table parsers (6,387 instructions), the listbox (3,316), static data, object lifetimes, the main
  loop, the console, the path graph loader, the spell cast.
- **Another correction:** the path graph loader of `game/pathfinding.cpp` (8 functions, 1,499 instructions; it reads every level's
  path graph) was in no plan. The file has had a Rust module since 2026-12-12 and so counted as done, as `living_entity.cpp` did.
  No whole unit is missing any more: each of the 410 linked objects belongs to a plan.
- 65 of the 430 ran in no scenario. Whether a player can reach them is **Unknown**.
- The rehearsal of the switch (`link-build --retire`) now builds the Rust exe without the C++ of 56 modules, up from 3. It stays a
  rehearsal: no module's C++ leaves a normal build before the end (owner, 2026-12-17).

**The order from here (Inferred)** *(superseded the next day, below)*: round 12 takes the 430, the script editor and the listbox; round 13 the host, the Vulkan renderer,
the features and the OpenGL and DirectSound functions, for which the tables above still say round 12; then the switch.

**Correction (2026-12-20): two more rounds, because only functions had been counted.** Planning round 12 counted everything that is still C++
in the `--rust` exe (`tools/cpp-census.mjs --rest`, **Observed** on c418525a). The list of 430 functions holds. Two parts were in no plan:
- **Data:** 2,460 objects of the game and engine (2,307 variables, 153 constants, 70 MB, in 171 units) are still defined in C++, and Rust
  reads 1,282 of them there. "The data stays C++'s" stood in most modules' notes, but no plan scheduled the move.
- **Glue:** 8,865 functions (50,148 instructions) between the two languages. Most vanish when both sides are Rust; about 1,600
  (16,500 instructions) do something of their own (**Inferred** from a rule of thumb).

**The order now (Inferred):** round 12 the game's and engine's remaining code without the script editor
([plan](../../src/rust/notes/round12-plan.md), a draft that waits for the owner's go); round 13 the script editor, the listbox and the
data; round 14 the host, the Vulkan renderer, the features and the shims; round 15 the glue and the stubs; then the switch. Ready for the
switch means that the census of the rehearsal exe finds no C++ and that this exe has passed the full test. SummonerFix has no round yet.

**Owner, 2026-12-20:** go for round 12 (launched the same day from 7f28d2f8, 12 agents). The script editor waits for round 13 (round 12 only
makes it testable and compares our C++ editor with the original's). SummonerFix comes after the switch, and is then incorporated
directly into the Rust game's own code, not kept beside it. Whether a separate patch DLL for the original exe is still kept then is open
(Unknown); point 5 above, written on 2026-12-15, assumed it would be.

*Update (2026-12-21):* round 12 is done (234 functions: the allocators, the tables, the path graph loader, object lives, the main loop, the
console and saves; [results](rust-port.md#parallel-round-12-2026-12-20-to-21)). Round 13 runs in two stages: stage 1 (5 agents, done 2026-12-21,
the gate passed) made the data tool and moved wave 1 (10 units, 150 objects), the start-up device, the Rust input of the script editor, and
compared the editor with Sum.exe; stage 2 (the editor and the list box, the rest of the data) waits for the owner's go
([plan](../../src/rust/notes/round13-plan.md)).

*Update (2026-12-22):* round 13 is done. Stage 2 (11 agents, 2026-12-21 20:41 to 23:54) ported the script editor and the list box (195
functions) and moved the rest of the data; 108 live game and engine data objects stay C++, none of them the game's own data (61 start-up
slots, 38 type infos, one virtual table, 8 glue tables). The batch of 416 scenarios on four builds and the editor's 14 found no difference
from the round ([results](rust-port.md#parallel-round-13-2026-12-21-to-22)). Next: the REA upgrade (owner, 2026-12-21), then round 14, the
host.

*Update (2026-12-24):* round 15 is merged and tested, apart from its block on the owner's desktop ([results](rust-port.md#parallel-round-15-2026-12-23-to-24)). The condition set on 2026-12-20 is half met:
the census of the Rust-only exe finds no C++ of ours, and the exe has passed the recorded scenarios; the desktop block is open *(passed the same day, 2026-12-24)*. Then the switch and the list "Before the switch".
