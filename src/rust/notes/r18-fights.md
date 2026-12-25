# Round 18, lane "fights": G214, G240, G242, K251 (2026-12-25)

Written before any code change: what the code does (the original's instructions, `node tools/asm.mjs fn NAME`, and the Rust), and which golden
scenarios a fix may move. The results are below.

## What the code does

**G214, `phoenix_reposition_update` `0x497da0`. Holds (Observed, code).** Stage 3 with the dive flag, two or more members in sub-mode `0x2d`: `mid` is
the point between the first two, `dir` the unit vector across their line, and the first path goes to `mid + dir * 4.5` (`0x497f42`). When there is no
path, `0x497f5b`..`0x497f8a` load that finished world point, `fchs` all three numbers, and path to the result. No other use of the negated point.
The only reading that makes sense is the other side of the pair, `mid - dir * 4.5` (the negation was meant for `dir`, or for the offset).
After both fail the function goes on to its random point 3-6 m from `mid`, so the fallback is a preference, not a condition for the dive.

**G240, `ai_consider_life_drain` `0x4bf5a0`. The code is as described; the effect is not (Observed, code).** The total is added to the old score
(`0x4bf66f`..`0x4bf674`). But the function never says *whom* it picked: it has the list, the count and the current target **by value** (`ret 0xc`,
no store through the third argument) and returns the spell number at the first record whose share exceeds the roll (`0x4bf6c4`..`0x4bf6e7`).
`ai_combat_cast_frame` casts at `*out`, the caster's current target, set before the test. So the scores only decide *whether* the
spell is cast, and that does not change either: the last eligible record's share is `(old + total) / total`, at least 1 for an old score of 0 or
more, and `frand` is at most 32767/32768 (`0x581e9c` = 2^-15). With the scores set instead of added, the last share is exactly 1: the same answer.
Every old score is 0 or more (shares of earlier tests, or 0 in the Rust's zeroed list). One exception: earlier shares are NaN when a test's total was 0
(0 / 0); the original's `fcomp; test ah, 1; jne` takes a NaN as "cast", the 64-bit builds do not.

**G242, `pf_first_edge_crossing` `0x4a53d0`. Holds (Observed, code).** `0x4a544c` loads `a.x`, subtracts `hit.x`, and that difference is squared
twice. Five callers: `pf_trace_edge_crossings`, `pf_straight_walk_clear`, `pf_mark_nodes_visible_from_point`, `ai_probe_move_for_walls`,
`script_build_avoid_spline`. The first four move the start to the crossing found and go on from there on its layer.

**K251, `evil_urath_leap_check_path` `0x4c4200`. Holds (Observed, code).** Every crossing stores its distance to `*out` (`0x4c4327`); the smallest is
kept in `[esp + 0x10]` (`0x4c4329`..`0x4c4334`) and never read. The last crossing is the last wall of the last grid cell on the line.

## Golden scenarios that may differ
- G214: only a Phoenix fight that reaches stage 3 with two members down: `phoenix-*`, `combat-phoenix`, `writer-vfx-phoenix-dive`.
- G240: none (nothing to fix).
- K251: `lateboss-evil_urath`, `late_bosses-urath-console`, and `ls_temples-templeint2-*` if he leaps there.
- G242: any level with more than one layer; counted with a probe build first (below).
