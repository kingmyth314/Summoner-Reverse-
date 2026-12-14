# Notes of the parallel Rust round 1 (2026-12-13)

One file per module (`<module>.md`), written by the module's agent: the pre-port check (docs/future/rust-port.md,
"Before porting a module"), the function ledger, the check results, the times. The lead folds them into
docs/future/rust-port.md after the merge.

## Baseline (from the first two modules, 2026-12-12, one agent at a time)

- Agent speed: about 1,000 lines of C++ code per agent-hour (686 in about 40 minutes, 1,030 in about 55).
- Lead's game runs: about 2 hours per module (walk, door test, two 48-level soaks). Corrected 2026-12-13: that was the
  pilot's day with tool debugging; the second module's runs took about 40 minutes (each 48-level soak 14 minutes).
- A full x64 build alone: about 1 min 40 s.

## Round 1

| Module | Unit | Code lines | unsure / likely / functions |
|---|---|---|---|
| combat | game/combat.cpp | 1,989 | 0 / 7 / 69 |
| ghost_rider | game/unnamed_ghost_rider_0x4b9e70.cpp | 979 | 0 / 3 / 49 |
| camera | game/unnamed_camera_0x4778b0.cpp | 824 | 2 / 0 / 55 |
| matrix | vsdk/matrix.cpp | 616 | 1 / 1 / 53 |
| khosani_lab | game/level_script_khosani_lab.cpp | 1,017 | 0 / 2 / 48 |

Code lines: non-blank lines that are not a `//` comment.

## For the next round (lead, 2026-12-13)

- Three agents' worktrees started at d100044, before the slot commit 59c5d37; they fast-forwarded on their own. Push
  the prep commit first, or keep a fast-forward step in the brief.
- Rust statics that C++ reads as arrays must be `#[repr(C, align(16))]`: every module's counters crashed or would have
  crashed the merged build.
- One device for C++ member functions, and a shared accessor for the CRT rand state, would save each agent inventing
  its own.

## Coverage (2026-12-13, after the round)

`coverage.md`: every ported function of the five modules by class (ran in Rust in a repeatable scenario with an
identical trace; covered by a difftest whose per-function mutant was caught; unverified), with the evidence.
