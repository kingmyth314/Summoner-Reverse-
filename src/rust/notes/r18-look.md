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

## Results (2026-12-25)

Compared: the exe of the round's base (`base`), the same with logging (`diag`), and the exe with the four fixes (`fix`). Each fix is marked
`RUST_FIX: <id>` and always on. Unit tests: `mipmaps_565_use_every_row` and `credits_count_every_piece`; K210 and K271 have none.

| Bug | Result |
|---|---|
| K210 | fixed, **seen in the game** with the retail data |
| K50 | fixed, **seen in the game** with the retail data, OpenGL and Vulkan; small |
| K8 | fixed, seen in the game **only with a made-up table**; nothing changes with the retail data |
| K271 | fixed in the code, **never run**: no retail effect has such a glow, and a trial with changed data did not reach it |

**K210** (`tools/repro/look-snow-walk-east.txt`, **Observed**). Walking towards +x in the snowy Lenele: before, the upper right of the sky is nearly empty of
flakes (frame 540); after, the snow is even over the whole picture. The blue smoke also differs, only because it draws other random numbers. In a
diagnostic log the first cell that stays unfilled comes one frame before the first state difference in each scenario checked (`writer-fxs-snow-street` 1014 / 1015,
`writer-fxs-snow-luminar` and `lateboss-luminar` 1498 / 1499, `writer-ls-ionaext02` 807 / 808, `writer-ls-lenele3` 5304 / 5305, `ls_iona-levels` 808 / 809, `levels48` 6508 / 6509).
A trial build whose extra fill puts the random state back had the same state and sound as the original over the whole run in both `writer-fxs-snow` scenarios;
the only `GrTrace` difference was the polygon calls (83 frames of `snow-street`, none of `snow-luminar`). So the state differences there are the random numbers alone.

**K50** (`tools/repro/look-water-far.txt`, **Observed**). Wolong's water, frame 180: near water is identical, the far band under the horizon differs. Before, its waves are smeared
and too tall; after, they are finer. The scene is dark, so the difference is hard to see without brightening (looked at with the values times 5). The OpenGL and Vulkan pictures show
the same change; the validation layer reported nothing.

**K8** (`tools/repro/look-credits-lines.txt`, **Observed**). Retail table: count 382, strings 382; the OpenGL calls of all 2,700 frames and the captures are the same before and after.
With a made-up `data\tables\credits.tbl` (14 lines of `-A&&&...`, one line that wraps into 9 pieces, 8 last lines) the original counts 27 of 32 strings and
the credits end at "last line 3 of 8"; with the fix all 8 are drawn.

**K271** (**Observed**). None of the 2,575 meshes in the 193 retail `.rfx` files has the glow flag `0x40`. In `look-lamp-glow-effects.txt` the OpenGL calls are the same before and after.
The flag was then set on 26 meshes of `lpalaceint02-torches.vfx` in a test folder's `effects.vpp`: no glow was drawn, and the pictures equal the retail ones. Why is **Unknown** (not followed up).

### The golden scenarios

Judged with `tools/golden-diff.mjs`, diag and fix, 24 of the `batch` list and 7 of the `vk` list (with `--vkvalidate`: 0 errors, 0 warnings).

- **Differ because of K210** (state, and so everything, from the frames above): `writer-fxs-snow-street`, `writer-fxs-snow-luminar` (both lists), `lateboss-luminar`,
  `writer-ls-ionaext02`, `writer-ls-lenele3`, `ls_iona-levels`, `levels48`. No difference: `writer-console-snow` (both lists), `writer-motion-snow` (no step to +x).
- **Differ because of K50**, state and `GrTrace` as golden: `writer-tour-wolong`, `writer-tour-wolong2`, `writer-tour-ionaext`, `writer-ls-sewerboss` (uploads and a few picture cells),
  `writer-ls-wolong2`, `writer-tour-khosanistrng`, `writer-wave-iona` (uploads only), `writer-wave-wolong2-vulkan` (picture). `ls_iona-levels`, `levels48` and `writer-ls-ionaext02` have
  both causes. `GlTrace`'s hash of a draw includes the content of the bound texture, so its draw calls differ too.
- **As golden**: `writer-fxs-palace-lamps`, `game-lightmaps-walk`, `writer-lights-fire` (both lists), `lights-spot-captures`, `characters-levels`, `writer-tint-palace-vulkan`,
  `writer-wave-iona-vulkan`; `ls_temples-palace02` but for `pf_grid` (below). Known entries of `not-golden.txt` are not counted here.
- **Not from these fixes** (the base's code shows them too): `movie.txt` in the three credits scenarios (sound samples; **inferred**: the Rust Bink decoder, now the default);
  `pf_grid` and `doors` in the table image (dumped in `levels48`, base against fix: only `cells` and `_unk6c`, the fields of
  [round15-game1](round15-game1.md); in the other scenarios **inferred**).
- **Run to run**: three runs parted from golden in the camera while a key was held (`writer-tour-ionaext` and `writer-fxs-snow-luminar` vk with diag, `writer-lights-fire-vulkan` with diag and with fix),
  the known held-key cut by a focus change (**inferred**). Runs repeated with the base exe equal golden in all three, and with the fix they show only the differences above.
  `lights-spot-captures` had one stray picture cell once and none on replay.

Side observation (code, not changed): the ray of an effect's glow starts at the effect base's position, not the mesh's, so all glows of one effect would be hidden together.
