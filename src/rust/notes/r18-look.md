# Round 18, lane "look": snow, lamp glows, water mipmaps, the credits' line count (2026-12-25)

Four small picture bugs, fixed in the Rust only (`src/rust/pathfinding/src`); the C++ keeps them and stays the reference. The first part was
written before any code changed; the results are at the end.

## What the original does (read in Sum.exe with `tools/asm.mjs`, and in the C++), and what may differ

### K210, snow: `snow_update` `0x494ba0`
**Observed** (code): the row that scrolls in is handled `call snow_cell_update; test al, al`, then `je` (skip the fill) towards +x (`0x494db6`)
and `jne` in the other three directions (`0x494dfc`, `0x494e50`, `0x494e9c`). `snow_cell_update` is true when the cell has **no** block, and
`snow_cell_fill` returns at once without one, so towards +x nothing is ever filled.
What follows is larger than the bug page says (**inferred**): the per-frame loop later in the same call tests `flakes == NULL` *before* its own
update, and the scroll has just given the cell a block, so it does not fill the cell either. A cell that scrolls in while the camera looks
towards +x therefore starts with whatever its pool block held (the flakes of a cell that went out of view, usually behind the camera) and gets
2.67 new flakes per second. The hole is not only the edge row: the party walks into those cells before they are full, so all the air ahead
should be thin during a walk towards +x.
Fix: the same call as the other three (`refill`).
Golden scenarios that may differ: only those where snow runs (`lenele3a`, `lenele3d`, `ionaext02`) and the camera crosses a cell border towards
+x. The fill draws from the game's random numbers (three per flake), so from that frame on the random state, and with it the whole run, differs.

### K271, lamp glows on effects: `lamp_glow_update_effects` `0x484600`
**Observed** (code): the outer index walks `levelrender_sort_list` (`0x48461d`, `inc` at `0x484807`), `edi` walks `levelrender_attach_list`
(`0x48477e`), and `cmp edi, [esp + 0x20]; je` (`0x484785`) skips the attach entry whose number is the *sorted* number of the glow. In
`lamp_glow_update_lobjs`, where both indices walk the attach list, the same test keeps a lamp from hiding its own glow. An effect is no level
object, so there is nothing to skip.
Fix: no skip. Golden scenarios that may differ: those with an effect glow within 40 m whose number happens to be that of the one object that
hides it; then the glow's size (`GrTrace`, `GlTrace`, `PixTrace`) differs, no state.

### K50, 16-bit mipmaps: `gl_build_mipmaps` `0x54e0e0`
**Observed** (code): the 565 case moves its source by two texels per output texel (`0x54e5a8`) and by nothing at the end of a row (`0x54e5c2`), so
output row k averages source rows k and k + 1. The 888 and 8888 cases add the second row. Fix: row k reads source rows 2k and 2k + 1.
**Observed** (code): the Vulkan renderer (`host_vk_draw/tcache.rs`) calls the same function, so it has the same fault and gets the same fix.
Golden scenarios that may differ: those that upload one of the seven 565 water textures with stored levels; the uploads in `GlTrace`, and the
picture where a level of 16 x 16 or smaller is sampled. No state, no `GrTrace`.

### K8, credits: `credits_parse_table` `0x408620`
**Observed** (code): for the pieces of a wrapped line `cmp byte [edx + esi], 0x26` (`0x408862`) reads `credits_lines[start]`, the output buffer at the
input offset, and does not count the piece when that byte is `&`.
**Observed** (code): `credits_draw` uses the count as the number of strings to draw, and a line that is not wrapped is counted whether it begins
with `&` or not. So the test is wrong in itself, not only its buffer: with `line[start]` a wrapped `&` line would still leave the last line
of the credits undrawn. Fix: every piece counts, as every other line does; the count is then the number of strings in the buffer.
**Observed** (retail `credits.tbl`, all three languages): no `&` in the first 600 bytes of the text, no line longer than 170, no `&` line longer than
16, so the count is right with the retail data. Golden scenarios that may differ: none.
