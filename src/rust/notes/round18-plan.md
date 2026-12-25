# Round 18: the small things (2026-12-25)

The owner, 2026-12-25: "let's work on the other small things", and to think about what else this version could have. The second part is a list for the owner; nothing of it is started here.

## Rules for every fix
- Only in the 64-bit Rust game, always on, no switch (owner, 2026-12-25). The C++ keeps the bug and stays the reference. Marked `// RUST_FIX: <id>` in the Rust.
- First read the bug's paragraph in `docs/sum-exe/game-bugs.md` AND the original (`node tools/asm.mjs fn NAME`, the C++): most of these are "Observed code, inferred effect". A claim that does not hold is reported, not fixed.
- A fix restores what the code plainly means to do. Where the intent is open (a balance or a look the designers may have wanted), stop and report it.
- Show it in the game, before and after, by a scenario in `tools/repro/` that reaches it the way a player does; if only a poke or a unit test reaches it, say so.
- Before the first change, write down which golden scenarios may differ and why. Everything else must stay identical.

## Lanes
| Lane | Bugs | Files (nobody else edits them) |
|---|---|---|
| world | G7, G70, K171, K190, K293, K294 | cutscene, summon, doors and skills, conversation, sound |
| fights | G214, G240, G242, K251 | the bosses, spell choice, pathfinding |
| look | K8, K50, K210, K271 | credits, mipmaps, snow, lamp glows |
| sigs | the 1,126 compiler warnings "declared with a different signature" | declarations only |
| lead | F1 to F4 behind the editor; a silent new ambient navpoint | done, first commit |

Not taken: G216, K212, K270, K290, K295 (the intent or the look is open: the owner's), K14, K60, K91, K161, K291 (Direct3D, the CD, the old chat: not in this game), K211 (part of an animation question), and every latent bug.

## Order
The four lanes side by side; merge; the full comparison with the golden traces; docs (`rust-game-fixes.md`, `game-bugs.md`).
