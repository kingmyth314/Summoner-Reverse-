# Round 15: the glue, the stubs and the rest (plan, 2026-12-23; a draft for the owner's go)

## Summary

Round 15 is the last round before the switch. Its deliverable is **one exe built by cargo (`tools/spike-build.mjs`, the Rust entry `src/rust/game`, which owns
`WinMain` and the start-up order) from a `--retire all` configuration, whose census finds no C++ of ours and which passes the full test**. It does not delete C++ from the normal builds: the owner's rule (2026-12-17) keeps every module's
C++ as the reference until the switch, which is its own step after this round.

The plan starts from a measurement, not from the glue count of 2026-12-20. On 2026-12-23 the rehearsal exe with every module that can be
retired today (`--retire` 80, main ed35a7d8) still links this C++ (**Observed**, `tools/cpp-census.mjs --rest`, lists in the lead's round
folder):

| Part | Functions | Instructions | Its fate |
|---|---|---|---|
| reference bodies in 102 units, of the 38 modules `--retire` does not take yet | 1,664 | 107,859 | taken out: blocks placed so `--retire` covers all 103 modules |
| game functions still to port (62 static initialisers, among them the 61 start-up slots; 28 trivial; 3 constructors and destructors; 5 bodies, 2 of them the Direct3D and Glide draw lists) | 98 | 3,382 | the slots become a Rust start-up list; the rest ported or stubbed |
| multiplayer | 619 | 36,058 | stubs (owner question 2) |
| Direct3D and Glide | 130 | 13,694 | stubs (owner question 2) |
| the glue of the Rust modules (`modern/rust_*`, 115 units) | 9,684 | 57,067 | most vanishes when both sides are Rust (below) |
| the shim layers' C++ (on the `--rust` build: the OpenGL recorder 58, the GlTrace entry 6, the DsTrace writer 7, the handle table and lock 13; the rehearsal exe has 7 fewer, not yet sorted) | 77 | 8,583 | the recorder goes with check mode; the rest to Rust |
| the test harness and HostTrace (on the `--rust` build: sound-trace hooks 43, repro's rand, clock, alloc note, planted crash 7, HostTrace 3; the rehearsal exe has 8 fewer, not yet sorted) | 45 | 2,005 | to Rust first: a C++-free exe can only be tested through a Rust harness |
| link support (`operator new[]`; `x64_stubs.c`, `clang_support`) | 1 | 1 | to Rust |
| data: glue 317 variables (6.4 MB) and 154 constants, harness 101, host 51, game 61 (the start-up slots) and 8 constants, multiplayer 352, 26 live virtual tables | | | with their code |

The glue, sorted by the census's rule of thumb (**Inferred** from names and callees, not read one by one):

| Class | Functions | Instructions | Fate |
|---|---|---|---|
| D callbacks whose target is Rust (a Rust module calls another through C++ glue that now leads back to Rust) | 5,697 | 13,383 | rewired Rust to Rust; the glue vanishes |
| B forwarders C++ to Rust | 2,075 | 2,689 | vanish once no C++ calls them |
| G callbacks that touch only a field, data or the C runtime | 887 | 2,862 | become Rust accessors or vanish |
| A reports, counters, initialisers (check mode's reports; the start-up slots) | 609 | 24,959 | reports go with check mode; initialisers become the Rust start-up list |
| I into the host, harness or C runtime | 177 | 757 | rewired |
| F into other C++, mixed | 134 | 728 | read one by one |
| K helpers inside the glue | 114 | 2,235 | ported |
| H into glue helpers | 53 | 5,375 | ported |
| E into C++ still to port | 48 | 105 | follow their target |
| J own work, no game call | 40 | 1,090 | ported |
| C forwarders with work (over 40 instructions; the registry dump, audits) | 14 | 3,339 | ported or dropped with check mode |

## Step 0 (serial, before any lane)

0. **The test machine's sound first.** After the second desktop block (2026-12-23 14:37) every audio endpoint reads "not present"; golden
   sound traces made before the owner restores the devices would be void.
1. **Golden traces.** After the switch no settled build stands beside the Rust one. Freeze the settled build's traces of the batch now (state,
   screen, Gr, Pix, Gl, sound, file, host, movie) as the reference, with the exe and its `.addr` kept beside them, and list what cannot be
   golden: unpaced `DsTrace`, `Antialiasing=4`, `writer-wave-iona-vulkan`, the path grid and door records, the four scenarios that crash.
2. **The reference tag.** `cpp-reference-2026-12-17` predates five rounds of changes to the C++ (the `cpp_*` renames, the settled values, the
   host switches). Proposed: a new tag at the commit whose settled build made the golden traces (owner question 3).
3. **Close the Unknowns that need the C++ or check mode to see:**
   - the two `--rust-check`-only differences (`keys-bindings-mouse`, one extra random call from frame 423; `writer-ls-jadetemple-v2`,
     pixels at 6,420 and 6,480; 3 of 3 each): the check glue running a side effect twice, or a real difference;
   - the Vulkan shutdown lines missing under `RustHost=0`;
   - `walk-masad`, where a blend factor fault changes the game state;
   - the four scenarios that crash in every build.
4. **The cargo exe from the rehearsal's objects.** `spike-build --from` the `--retire` 80 folder fails to link (**Observed** 2026-12-23: the
   retired modules' names, first the Phoenix and Undead Rider functions, are undefined): link-build's `/alternatename` aliases for retired
   modules are not passed to cargo's link. Fixed first, then a few scenarios played on that exe; from then on the acceptance builds it.
5. **Check mode and the rewiring.** Check mode's C++-first replay may run through the class D callbacks. Verified on one stateful module
   before the rewiring tool is designed; the rewiring sits under the `retired_*` cargo features, as the host parts' does, so `--rust` and
   `--rust-check` keep their glue.
6. **What a player reaches today** in the 64-bit Rust build when picking Multiplayer, and whether Direct3D or Glide can be selected at all
   (**Unknown**; it decides whether the stubs change anything a player sees).

## Lanes (Inferred sizes)

**Stage 1: what the rest needs (about 6 agents).**
- **harness:** the 43 sound-trace hooks, repro's `rand`, `srand`, clock, alloc note and planted crash, HostTrace, the DsTrace writer, the GlTrace
  entry and the sound shims' handle table and lock in Rust; dual mode (`RustTraces=2`) as in round 14.
- **retire_a, retire_b, retire_c:** retire rows for the 38 modules `--retire` does not take (**Observed**, link-build's defines against the
  80): ai, ai_move, bitmaps, boss_ai, ca_mesh, camera, char_harm, char_motion, char_records, characters, ds_layer, ds_trace, engine_misc,
  game_misc, game_sound, gl_backend, gl_trace, harness, input_os, levelrender, localize, ls_iona, ls_lenele, ls_temples, ls_wolong, ls_world,
  mem_time, objects, parse_strings, pfgeom, registry, sndstream, sound_lib, ui_gadget, ui_window, vecquat, vfile, vfx. What holds each is
  read again from the rehearsal's census (`retire.md`'s table of 2026-12-19 is stale: one live camera reference now, not three).
  The largest: `living_entity.cpp` (131 bodies, 13,186 instructions), `parse` (43, 7,104), `gr_opengl` (44, 4,490).
- **rewire tool:** a tool that finds each class D and B glue function, its Rust caller and Rust target, and rewrites the call Rust to Rust in a
  branch the lanes of stage 2 then check; measured on two modules first.
- **game:** acceptances, then the stage 1 gate (the batch on `--retire all-so-far`).

**Stage 2: the glue and the stubs (about 8 to 10 agents).**
- **glue lanes (5 or 6, by module groups):** the rewiring of classes D, B, G, I, E; classes H, J, K and F ported; the 26 live virtual tables
  as `#[repr(C)]` tables; the variadic `modern_log` and `exp_log` replaced by non-variadic Rust once no C++ calls them.
- **startup:** the 61 start-up slots and the other initialisers as one ordered Rust list, proved by `tools/init-trace.mjs` (the order stays
  the original's).
- **data:** the glue's, harness's and host's data objects, and the multiplayer and Direct3D and Glide data the stubs keep.
- **stubs:** multiplayer, Direct3D and Glide as Rust stubs (owner question 2), and `src/link`'s C.
- **game:** acceptances; at the merge the batch on four builds (settled, `--rust`, `--rust-check`, `--retire all`), dual, Vulkan with
  validation, saves both ways, `Sum-orig.exe` loading a Rust save, and the golden traces against `--retire all`.

**The done line:** `cpp-census --rest` on the cargo-built `--retire all` exe lists no C or C++ compiled from our sources, outside what the owner keeps
(question 1), and that exe passes the merged batch and a desktop block.

## How it is accepted

As in round 14: each lane's difftest or dual mode, three planted faults caught in the game, the settled build against `--rust` and the
rehearsal exe in every repeatable trace, Vulkan validation 0/0. New: the golden traces against `--retire all`, which is the comparison the
switch will rely on.

## Runs on the owner's desktop

One block at the end of stage 2, as in round 14 (screen modes, brightness, movie sound), told to the owner first; only if the stubs or the
glue lanes touch the host (Inferred: the rewiring does).

## Time (Inferred)

Stage 1 about 4 to 6 hours; stage 2 about 6 to 10 hours to merged; the batch about 10 hours. The rewiring is mostly mechanical, so the tool's
first measurement on two modules sets stage 2's size; if the tool cannot rewrite a class, that class is read by hand and the round grows.

## Questions for the owner

1. **Where "no C++" ends.** Proposed: no C or C++ compiled from our sources. What stays: Windows' DLLs, the C runtime of llvm-mingw (the
   Rust calls its `sprintf` so its lines match the C++'s byte for byte), FFmpeg's DLLs, the Vulkan loader. The alternative, formatting in Rust,
   changes the traces' bytes and the golden comparison.
2. **The stubs.** Multiplayer, Direct3D and Glide are not ported (owner, 2026-12-17). Proposed: their entry points become Rust stubs that log
   once and do nothing, and the game's menu offers neither multiplayer nor those renderers in the Rust build. Or: keep the C++ of those parts
   linked until a later decision.
3. **A fresh reference tag** at the commit whose settled build made the golden traces (proposed), beside `cpp-reference-2026-12-17`.
4. **Check mode in the done exe.** The `--retire all` configuration must compile check mode, its reports (glue class A) and the OpenGL
   recorder out, or its census cannot be empty. They stay in `--rust-check` until the switch. The question is only when they leave the
   source: at the switch (proposed) or later.
5. **The test machine's sound devices** (step 0 item 4): a replug or a restart, by the owner.

## The owner's answers (2026-12-23)

1. **"Let's try for rust only if we can."** So the done exe also formats its numbers in Rust instead of the C runtime's `sprintf` (each
   formatter checked against the C runtime's output, as the round 14 difftests do), and FFmpeg's Bink decoding is a candidate for Rust
   (below). What cannot be Rust: Windows' own DLLs (DirectSound, OpenGL's `opengl32.dll`, the Vulkan loader, the GPU drivers) and the small
   C start-up code the toolchain links into every Rust exe on Windows.
2. **Multiplayer, Direct3D and Glide:** the owner asked what porting them would cost. **Observed 2026-12-23:** this Windows has no 64-bit
   `d3dim700.dll` (Direct3D 7's immediate mode is in `SysWOW64` only) and no Glide DLL at all, so the 64-bit game cannot run either renderer
   (Inferred: `IDirect3D7` cannot be created in a 64-bit process); ported, they could neither be tested nor used. Multiplayer: 619 functions
   and 352 data objects, about an extra round of porting, and no test exists for two games playing together yet (**Inferred**).
3. **The fresh reference tag:** accepted ("more of a suggestion than a question, go ahead with it"). Made at step 0, at the commit whose
   settled build makes the golden traces.
4. **Check mode:** the owner asked whether it is worth keeping for later work. Check mode compares each module's C++ with its Rust, so it
   has nothing to compare once the C++ is gone; the golden traces take its place, and the trace instruments themselves are Rust already and
   stay (**Inferred**).
5. **Sound:** back (the USB speakers' endpoint is active again, 2026-12-23).
6. **Up to 20 agents** (owner, 2026-12-23). The test machine has 8 cores and 16 GB; builds share three slots and games four, so more agents
   speed the porting only until the build slots fill, and the batch is bound by the game slots (**Inferred** from round 14: 5 hours of
   porting, 9.5 hours of batch).

## Step 0 results as they arrive

**probe (2026-12-23), notes [round15-rewire-design.md](round15-rewire-design.md) and [round15-stubs.md](round15-stubs.md):**
- **The rewiring must sit under the caller module's `retired_<m>` feature (Observed):** check mode records and replays the world calls through the
  class D callbacks. Rebinding one in the input_os difftest gave 5,604 differences, another 590, against 0 unchanged.
- **Class D:** of 5,697 callbacks about 80% can be rewritten by a tool as they are and 86% with generated argument adjusters (Observed counts; no
  rewired module has been built or run yet). 559 do their own work and 58 are other: by hand. 85 wait for the harness lane. Class B needs no rewrite.
- **Correction to this plan's table, "multiplayer: stubs":** 95 live functions of the multiplayer units are called from outside them, and some run
  in every single-player game (bitmap loaders at start-up, `chat_reset`, `elevator_popup_frame`, `container_spawn_loot`, `door_find_by_mesh`,
  `door_pick_by_mesh` and others). These are **ported, not stubbed**: a new stage 1 lane, `mp_shared`, reads all 95 and sorts them.
- **Multiplayer on the menu (Observed, no `ConnectionSpeed` set):** the game's own "Connection speed undefined" box, then back to the menu.
- **Direct3D and Glide:** `Renderer=Direct3D` or `Glide` can be chosen today, but the 64-bit process gets no Direct3D 7 interface and no Glide DLL
  (Observed out of the game), so the game would stop in an error box (Inferred). Proposed: the done exe uses OpenGL instead and logs one line
  (**the owner decides**; it differs from the C++ build).

**spike (2026-12-23), notes [spike.md](spike.md):** the cargo exe now builds from a `--retire` folder: link-build writes the retired modules' aliases
and features into `retire.json` and spike-build reads it. On 10 scenarios it plays as link-build's `--retire` 80 exe does (Observed; differences only
in window focus lines, sound device answers and the addresses the Vulkan DLLs load at). **Start-up order (Observed):** the C runtime runs our 87 C++ static
initialisers, the same ones in the same order in all four exes, then `main` (Rust in the cargo exe), then the C++ `WinMain`, which owns the rest.
So the startup lane has 87 initialisers to order, not only the 61 slots.

**Stage 1 launched 2026-12-23 17:12, before step 0's last three jobs end** (golden, unknowns, bink need no lane's code): harness, rewire, retire_a,
retire_b, retire_c, and two lanes this plan did not have: `mp_shared` (above) and `format` (the C runtime's number formatting in Rust, after an
inventory of every C runtime function the crate uses). The game agent follows when the golden batch frees the game slots.

**Direct3D and Glide (owner, 2026-12-23: "take out those options or potentially port them"):** taken out of the 64-bit game. A port has no target: 64-bit
Windows has neither Direct3D 7 nor Glide, so it would be a new renderer, which Vulkan already is. The 64-bit builds, C++ and Rust alike, answer OpenGL
for `Renderer=Direct3D` or `Glide` and for `-direct3d`, and log one line; the back ends become stubs in the retired build (lane `mp_shared`). The original 32-bit
game keeps both through dgVoodoo 2, so SummonerFixConfig still lists them, marked "32-bit games only".

**Stage 1 merged, 2026-12-23 21:00 to 22:00 (Observed unless marked):** all seven lanes, the Bink decoder (`[Debug] MovieDecoder=rust`, default still FFmpeg) and the
golden traces (461 scenarios; `tools/golden-diff.mjs`). `--retire all`, `--rust` and `--rust-check` link with unresolved 0 and multiply defined 0; the strict sweep
5,618, 0 lost; align-check 0. Then the rewiring tool was applied to every module at once (5,005 of 7,637 declarations bound; the `--rust` exe's
code and data sections stay byte for byte the same), so stage 2's lanes start with what needs a hand.
- **Fault F1, found by the game agent and fixed:** in the retired build a console command without its argument ended the process. The console's error jump
  (`longjmp`) unwinds, Windows asked `rust_eh_personality`, and the stub returned nothing, so Windows took a leftover register for its answer. It returns
  ExceptionContinueSearch now. The search for a crash's handler goes through the same stub (Inferred: crash reports could have been lost).
- **Bink:** the picture is bit-exact on all 5,139 frames; 0.054% of the sound samples differ from FFmpeg's by 1 (the owner is asked).
- **Left in the retired exe:** 91 small functions of the game's units, 3,738 of glue, 26 virtual tables, about 575 data objects.

**Stage 2 launched 2026-12-23 22:10 from edc85a1c, 8 lanes:** scripts, render, screens, characters, world, system (the glue by module), objects (virtual tables, constructors,
the widget classes), startdata (the start-up list, `WinMain`, the data). The acceptance batch of stage 1 goes on beside it on the bulk-rewired exe.

**Stage 2 merged, 2026-12-24 01:00 (Observed unless marked):** all eight lanes. The `--retire all` exe has no live C++ function, data object or virtual table of the game, its glue or its
host (`cpp-census --rest`), and `spike-build --no-cpp` links the cargo exe with none of the C++ objects: the first Summoner exe in Rust alone. What is
left in it that is not Rust: the MinGW start-up and C runtime, and libunwind. Movies still go through FFmpeg's DLLs.
- `--rust` exe of the merged lanes: code and data byte for byte the same as before stage 2. Strict sweep 5,618, 0 lost.
- First play of the Rust-only exe: the 26-scenario smoke list equals golden (one scenario on its second run: a lost window focus), the console errors, a planted crash with its report.
- Stage 1's acceptance on the bulk-rewired exe: 417 played, 388 equal golden at once, the other 29 explained: 19 differ only in table bytes nothing writes, 3 have one picture
  cell off (the settled exe does it too, 9 of 417 pairs of runs; cause Unknown), 6 equal golden on replay, 1 was fault F2.
- **Fault F2, fixed:** the Rust harness evaluated a command inside "does the answer still fit", so commands stopped running once the 16 KB answer was full. Not in the game's code.
- `glue-rewire --abi-check` had passed without checking (its IR lacked the retired features); it refuses such an IR now. On the merged tree: 27,519 calls, 10 harmless lines.
- The full acceptance on the Rust-only exe (417 batch, 14 editor, 30 Vulkan scenarios) started at 01:01.

**Full acceptance of the Rust-only exe, 2026-12-24 (cargo exe of b830f234, linked with `--no-cpp`; Observed unless marked):** 417 of 417 batch, 14 of 14 editor and 30 of 30 Vulkan
scenarios played (Vulkan: 0 validation errors, 0 warnings). No fault found in the exe. Batch: 389 equal golden at the first run, 28 not:
- 20 table image only: 19 with the same differences in a dump of the settled exe (bytes nothing writes); `writer-ls-lenele3` equal golden on replay.
- 1 table image, `writer-ls-khosanistrng-act1`: equal golden on replay; no settled dump, so its class is **Inferred**.
- 2 with one stray picture cell, gone on replay (the settled exe has such cells too; cause **Unknown**).
- 2 with the focus lost: state equal golden on replay; `gametarget-ground-point` then had one stray cell elsewhere.
- 2 where golden read files after the script's end (`phoenix-dive`, `writer-spells-hit04-blind-flece-v2`): only the length of the file list differs, the same way twice.
- 1 `items-popup`: every common frame equal before the 16 KB command buffer cuts the script; it ends at another frame since F2 was fixed. To be split.
- Correction, 2026-12-24 03:10: `writer-ls-lenele3` has a dump now and belongs to the same class, so 20 scenarios are of that class by dump (not 19).

**After the full run (Observed; details in [round15-game1.md](round15-game1.md)):**
- Check mode (`--rust-check`, 10 scenarios): 104 modules, 0 differences; 120 trace twins identical. Some sound calls differ from golden there, cause not traced.
- Saves (a town, a dungeon, late in the story): the Rust-only exe, the settled exe and `Sum-orig.exe` read each other's saves with equal fields (clock and description apart); the first two write
  byte-identical saves from the same source. Not run: `Sum-orig.exe` loading a save the settled exe wrote.
- `summoner.cfg` and the registry dump byte-identical; the logs differ only in measured times and the instruments' start-up lines. `FillAlloc=0xCD`: 3 scenarios equal.
- `items-popup` split into three parts. The old scenario's popup part tested almost nothing (it opened and closed the popup within one frame). The new parts trace the popup's state for all 360
  item types, but **the popup is still not drawn there**: its drawing over all types is not covered.
- Not run: PlantCrash on this exe (it passed on the exe before it), the five scenarios that change the desktop, five without a golden run.
