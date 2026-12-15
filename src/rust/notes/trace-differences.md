# The trace differences of the source-coverage builds (2026-12-15)

Round 4, step 0 ([round4-plan.md](round4-plan.md), "What round 3 taught"). Round 3 saw trace differences only on
`--profile-units` builds, never on plain, `--rust` or `--rust-check`: `combat-phoenix` frame 3, `combat-serpent`
frame 464, `tiger-fight` frame 848 (and other Phoenix-save scenarios at frame 3), always the living characters' hash.
Round 3 inferred a memory-layout effect.

## Result

**Cause (Observed):** `character_instance::blend_bone_keys` (0x5198d0, `vsdk/character_instance.cpp`) reads its local
`quaternion result` without writing it when no anim has a nonzero weight for the bone (the "never-written quaternion"
of [character_instance.md](character_instance.md)). That happens for the root bone of a boss rider and its mount
(`WarHorse1` and `Phoenix Rider` / `Serpent Rider` / `Tiger Rider`) on the first frame of a new action anim, when that
anim's fade-in weight is still 0. The value is whatever an earlier call left at that stack address. The root matrix
built from it goes through `extract_angles` into `turn_end` (the action anim has root rotation), and the rider is
turned by that heading for one frame.

The 29-unit coverage build leaves different bytes on the stack than the plain build. In plain they give a heading of
about 0; in the coverage build they give 180 degrees. The difference is in **stack contents**, not static data layout.

**Settled (Observed):** with `result` set to the identity (the Rust builds' settlement, here as
`--define CI_RESULT_IDENTITY` in a C++ build), the 29-unit coverage build gave the same trace as plain on all three
scenarios, over 6,000, 6,000 and 6,600 frames. The plain build with the identity also matched plain.

## What was run (Observed, 2026-12-15, commit 7baaae7 plus this experiment)

Builds: `--config experimental --compiler clang --arch x64`, plain and `--profile-units` with round 3's 29 units
(`r3-units.txt`); test folder `rebuilt-test`, `repro-run` defaults (`FixedSeed=12345`, `1/60`), dump windows around
the differing frames.

| Run | Result |
|---|---|
| plain vs plain, `combat-phoenix` | identical, 6,000 frames |
| plain vs 29-unit coverage, `combat-phoenix` | frame **3 only** (the `l` and `h` hashes; frames 1-2 and 4-6,000 identical) |
| the same, `combat-serpent` | frame **464 only** |
| the same, `tiger-fight` | frame **848 only** |
| plain + identity vs plain, all three | identical (6,000 / 6,000 / 6,600) |
| coverage + identity vs plain, all three | **identical** (6,000 / 6,000 / 6,600) |

The field at each frame (the dumps; character handle 2001, type 9 in all three):

| Scenario, frame | Plain | Coverage build |
|---|---|---|
| Phoenix Rider, 3 (anim -1 to 2) | pos y 6.486, orient about identity | pos y 5.700, orient diag(-1, 1, -1) (180 degrees about y) |
| Serpent Rider, 464 (anim 2 to 4) | pos y 0.537, orient about identity | pos y -0.249, orient diag(-1, 1, -1) |
| Tiger Rider, 848 (anim -1 to 2) | pos y +0.4008, orient about identity | pos y -0.4008, orient diag(-1, 1, -1) |

On the frames before and after, both builds agree. Plain shows a one-frame glitch at the same frame too: the Tiger
Rider's y drops from 1.76 to 0.40 and returns to 1.71, and the Serpent Rider's orientation jumps from about -0.73 to
the identity and back. In both builds the zero-weight root gives no root height. Only the heading and the sign of the
rider's offset come from the garbage.

**The experiment's log** (a build with `fprintf` in `blend_bone_keys` and at the end of the root branch of
`build_bone_matrices`; diff kept in the investigator's scratch folder, not committed):
- the count-0 case fires for the mount and the rider together, twice per frame, at the frames above: 2 frames on
  `combat-phoenix`, 1 on `combat-serpent`, and on `tiger-fight` 1 at frame 848 plus about 250 frames for the summoned
  Golem late in the fight;
- the garbage is varied: zeros, `3f800000 0 00f438f7 0` (x = 1: 180 degrees about x), pointer-like words
  (`064fcf90 011b0156 ...`), `0c3a9310 0 f0000000 0` (z = -1.6e29). It changes with any code change on the path. With
  the log added, the coverage build's Phoenix difference moved from frame 3 to frame 4. At that frame the coverage
  build's mount root matrix was diag(1, -1, -1) and `turn_end` was `40490fdb` (pi); the plain build's was the identity
  and 0;
- the `blend[action_anim] = 1.0f` write with `action_anim == -1` (below the array): not on `combat-phoenix`. *Corrected
  later the same day:* on `tiger-fight` it ran 250 times, all for the summoned Golem's root bone (count 0, no action
  anim), late in the fight. It is not part of the three differences, because the identity alone removed all three. It is
  a second stack-dependent spot for later traces (an out-of-range write below `blend[]`, Inferred harmless here).

## Earlier statements corrected

- "Inferred: memory layout" (round 3) is **wrong in kind**. Static data layout is not involved. What differs is what
  earlier callees leave on the stack, which changes with the code that runs, and instrumentation changes that code.
  The lead's bisection also fits this (every subset of the 29 units identical, only the full set different, on an
  older commit). Any subset leaves different garbage, and most garbage gives a heading close to plain's.
  The lead's 13-unit survey build of 2026-12-15 fits too (Observed by the lead: identical to plain on all 56
  scenarios, the three above included). Its units do not include `character_instance`, `quaternion` or `vector`, and
  whether its garbage gives a heading of 0 is a matter of chance (Inferred).
- "Lasting" difference on the 29-unit build (round 3): **not reproduced**. On this commit all three are one frame
  only, and so were the round-3 traces of `combat-phoenix` in the scratch folder (`plain-cp.txt` against
  `traces/combat-phoenix.txt` and `prof-cp2.txt`: frame 3 only). **Unknown** where a lasting difference was seen. A
  different garbage heading could plausibly last, for example by turning the rider at a moment when an AI decision
  is made (Inferred).

## Can the plain or Rust builds hit it?

- **`--rust` / `--rust-check` (Observed in the code):** no. `RUST_CHARACTER_INSTANCE` is set by those flags, and both
  sides start `result` at the identity. The value no longer depends on the stack, so moving data or code into Rust
  cannot change it.
- **Plain, fixed and shipped C++ builds:** yes. They read the garbage, and the run repeats only because the same
  binary leaves the same bytes. A change in the C++ code on the call path can change plain's heading at these frames.
  That would show as a plain-vs-`--rust` difference with no porting error (Inferred). Static data moved into Rust does
  not change plain's stack (Inferred), so it is not a reason to hold back round 4's module 10 (characterinfo). On
  these three scenarios plain's garbage happens to equal the identity's result (Observed above).
- **The original Sum.exe:** `blend_bone_keys` byte-matches it (`vc6-matches.txt`), so the original reads the same
  uninitialised stack slot. Inferred: a mounted boss can show a one-frame turn or offset when an action anim starts.
  Not seen in the game, so it is not in `docs/sum-exe/game-bugs.md`.

**Suggested for the lead (not done):** settle it in the plain x64 build too, by giving `FIXED_BUILD` or `MODERN_BUILD`
the identity (`CI_RESULT_IDENTITY`'s line). Plain and `--rust` would then agree here by construction, and later
coverage builds could not differ for this reason. The shipped bytes would not change. It needs a fix id or a D number.

## Files

- `src/decomp/vsdk/character_instance.cpp`: `CI_RESULT_IDENTITY` (`link-build --define`), in no configuration.
  Sweep `VC6_STRICT=1 node tools/vc6-sweep.mjs --check src/decomp/vc6-matches.txt`: 5,618 matched, 0 lost (Observed, 2026-12-15). The renamed define was rebuilt and rerun: coverage + identity identical to plain on all three.
- No new scenarios. The runs used `combat-phoenix.txt`, `combat-serpent.txt` and `tiger-fight.txt` with
  `--dump-from` / `--dump-to`.
