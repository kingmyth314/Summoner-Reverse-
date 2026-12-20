# Round 11 of the Rust port: plan (draft, 2026-12-19)

Drafted on 2026-12-19 at the owner's request, after round 10 (pushed, 7e9c4e16), with the advisor. **Launched on the
owner's go the same day.**

## Summary

Round 11 has two halves, with 10 agents:
- **The rest of rendering:** 146 functions that turn the game's drawing calls into pixels (`gr_opengl`, `bmpman`,
  `targautils`, `levelrender`, the JPEG writer). 56 of them were never reached by a scenario. Three lanes.
- **The characters:** `game/living_entity.cpp`, 5,952 lines, which every earlier plan missed. Three lanes.

Before the porters can be accepted, step 0 makes the full batch compare **pixels in every scenario**. In round 10 only 103
of the 289 scenarios took a capture; the others compared the game state alone.

## What the planning found (Observed, 2026-12-19)

**`living_entity.cpp` was never planned.** It was not in the round-6 survey ("the unit was not profiled",
`characters-design.md`), and the plans since then were made from that survey. Round 3 ported one function of it, the
allocator. The rest is still C++ in the `--rust` exe: how spells hurt a character, status effects, death, experience, loot,
movement on the ground, saving and loading a character.

**How it was found.** The functions of every object of the plain and the `--rust` build were compared: the same name in the
same unit, with about the same number of instructions, and not a `cpp_*` reference copy. Outside multiplayer, the editor,
Direct3D, Glide and round 11's own units:

| What is still C++ under its own name | Functions | Instructions |
|---|---|---|
| real bodies | 462 | 48,571 |
| of these, `living_entity` | 108 | 14,018 |
| static initialisers, constructors, destructors, operators, console glue, trivial functions | 353 | 7,311 |

The plain build's units hold 389,667 instructions without multiplayer, Direct3D and Glide. **462 is an upper limit.** Many of
them have a reason in the notes: no live caller (the window parsers), or a file object with a destructor on the stack (the
table parsers). Some may be ported and only keep their old name (**Unknown**: `combat` and `s3d` have many entries although
their lanes were whole). `living_entity` is certain: the file has only a handful of `RUST_*` blocks, none around those functions.

**So "round 12, then the switch" was too short.** See "After round 11".

## Round 11: scope

| Lane | Units | Functions | Never reached (r6) | Notes |
|---|---|---|---|---|
| 1, OpenGL | `gr_opengl` | 54 | 17 | every draw, mode and texture change; 347 to 460 million calls for the hottest |
| 2, pictures | `bmpman`, `targautils`, `unnamed_jpeg_write_0x5565e0` | 79 | 34 | the bitmap table and the file readers; `bm_handle_to_index` 703 million calls |
| 3, level drawing | `levelrender` | 13 | 5 | 11 functions marked `likely` or `unsure`; `levelrender_depth` 1.3 billion calls |
| 4, characters: harm | `living_entity`: damage, spells, status effects, death | about 36 | not surveyed | `get_hit_by_spell` is the largest function left |
| 5, characters: motion | `living_entity`: movement, ground, head, the frame | about 36 | not surveyed | runs for every character every frame |
| 6, characters: records | `living_entity`: creation, items, experience, loot, save and load | about 36 | not surveyed | the save bytes have a check (`FileTrace`) |

Lanes 4 to 6 share one C++ file: each owns its functions' rename windows, its own Rust file and its own glue file. Step 0
draws the exact line between them.

Not in scope: the Direct3D and Glide halves of `levelrender` (two functions), and whatever has no caller.

## Step 0: before and beside the porters

1. **Pixels in every scenario (the helper, first).** `[Debug] PixTrace=N`: a hash of the finished picture every N frames,
   under OpenGL and Vulkan. `GlTrace` stays on in the batch too, if its cost allows. Measured first: what N costs.
2. **The settled build against itself:** all 289 scenarios twice, in one folder each, with both. A scenario that does not
   repeat has another never-written value (as the font atlas in round 10). It is settled before any lane is accepted.
3. **Record and replay in the OpenGL shims.** They only log today. Check mode needs round 9's form: the C++ runs first, the
   Rust replays its calls and gets the recorded answers. Otherwise a texture would be made twice.
4. **No standing exceptions.** A save written during a repeatable run gets the fixed clock's date. Then the captures that show
   a save's date (round 10's only differing pictures) must match, which also proves that explanation.
5. **The survey that was missing:** reach and call counts of `living_entity`'s functions, and the exact split of lanes 4 to 6.
6. **The ledger of what is left (one agent, all round):** every one of the 462 functions and of the 353 small ones, with one
   answer: ported, no live caller, or still to port. `--retire` then grows from the three modules it has had since round 7 to as
   many as the ledger allows, so that the rehearsal of the final removal means more.

## Rules for the rendering lanes

- **Memory is part of the behaviour.** `bmpman` and `targautils` allocate with the game's `operator new`, from whichever
  memory pool is current. The Rust makes the same allocations, of the same size, in the same order, through the C++ operator.
  Otherwise every later block moves, and reads of old memory differ between the builds.
- **Real data:** the difftest reads every picture of the game's archives on both sides (read, convert, mipmaps, upload
  bytes). No game file goes into the repository.
- **JPEG screenshots:** `jpeg_write_file` is ported and keeps calling libjpeg 6b, a C library that `link-build` compiles from
  `third_party/jpeg6b` (git-ignored). An agent's worktree lacks that folder, links a stub and writes empty files (round 10's
  `writer-frame-printscreen`; the main checkout's builds write 71 to 87 KB): **copy `third_party/jpeg6b` into each worktree**,
  as `Summoner/Sum.exe` is. An all-Rust game cannot keep a C library: Windows' GDI+, which `windows-sys` covers, can replace it
  in the host round without a download. That goes on the list "Before the switch".
- **Formats the game does not ship** (PCX, MPEG-2 stills) are ported if a caller exists and tested with made-up files.
- **`levelrender`** is read against the disassembly first, all 11 marked functions, the order of float operations above all.
  `levelrender_wave_lobj` gets a planted fault: no check has been shown to see it.
- **Callers that stay C++:** `vk_tcache`, `vk_scene_level`, `vk_dispatch` and `experimental/hires.cpp` use these units. Vulkan
  scenarios are part of each rendering lane's acceptance, not only of the merge.

## Rules for the character lanes

- They are game state: check mode compares whole character records, and the state trace sees HP, status, position and flags.
- `get_hit_by_spell`, `on_death` and the loot use `rand()`: the number and order of the calls must be the same.
- Dual calls against the original for the marked functions and for the damage functions, on saves with spells and status effects.
- Many Rust modules call these functions (combat, the AI, spells, the bosses). They keep calling the C name this round.

## The agents (10)

Six porters; the helper (step 0, items 1 to 4); the ledger agent (items 5 and 6); the scenario writer (the unreached texture
converters, levels with waving water, every status effect, level-ups, loot); the game agent.

**From round 10:** one build per branch, made by the game agent; four test folders; `savetest\` copied before every batch;
no timing while anything else runs.

## How it is accepted

- **Per lane:** state trace, `GrTrace`, `GlTrace`, `PixTrace` and captures identical between the settled build and `--rust`;
  `--rust-check` with no difference; planted faults caught by the check that covers that layer; all mutants caught.
- **At the merge:** the batch on four builds with pixels in every scenario; Vulkan on at least 20 scenarios; the sweep; every
  difftest of the round.
- **Speed:** at most 5% slower than the C++ build in all, rounds 1 to 11 together. Round 10 stood at 0.6% to 2.2%, about the size
  of the test's noise. So the test changes: longer runs, and only the frames are timed, without the load. If the limit is
  passed, the hot calls between Rust modules become direct calls.

## Expected time (Inferred)

About 9 hours: step 0's double run about 1.5 hours beside the porters, the agents about 3.5 hours, the merge and its builds
about 45 minutes, the batch about 3 hours, the speed test 30 minutes or more.

## Questions for the owner

1. **The go for round 11**, with 10 agents.
2. **The characters now,** beside rendering, rather than in a round of their own. Recommended: rendering alone fills only three
   lanes, and the characters have the best checks of all.

## After round 11

The earlier plans said "round 12, then the switch". With the count above, that is not enough. What remains, in order:
- **Round 12, the rest of the game and the engine:** what the ledger finds still to port, the table parsers, the script editor
  and the listbox (about 7,800 lines), `summoner.cpp` (the main loop), the allocators.
- **Round 13, the host:** display, input, movies, brightness and the registry's rest, the Vulkan renderer (about 4,400 lines),
  the features in `experimental/` (about 2,600 lines), both shim layers, the test harness's C++ half.
- **Then the switch:** all C++ out in one step, after a full test, with the list "Before the switch"
  (docs/future/rust-full-port.md) worked off.

How many rounds that really takes depends on the ledger (Unknown until it is done). No date.

## The owner's answers (2026-12-19)

1. Go for round 11.
2. The characters go in this round.

## Results (2026-12-19 to 20)

Done: 245 functions in six modules, all six lanes accepted, 361 of 361 scenarios identical in the state trace, every picture and OpenGL
difference explained or shown not to repeat, speed within 1% of plain. Results: docs/future/rust-port.md, "Parallel round 11". Coverage:
`coverage.md`, "Round 11". What is still C++: `cpp-left.md`.
