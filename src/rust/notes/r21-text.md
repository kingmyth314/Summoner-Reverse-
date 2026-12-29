# Round 21, text: larger text (`[Display] TextSize`)

`[Display] TextSize` = 100 (default, the original), 125 or 150. Read once at the start of the game. Status: built and tested on 2026-12-29; step 0 below was written before any code.

## Step 0: every kind of running text (2026-12-29)

Fonts: one main font per interface layout, loaded once by `GameInit`: `sumbones640/800/1024.vf`, 15, 19 and 24 pixels high (**Observed**, the files).
Every text below uses it. Sizes are for the 1024 layout (the 640 and 800 ones are in proportion). "Lines" were counted with a script that
splits the texts of the game's tables with the font's own widths as `gr_split_str` does (**Observed**, 5,054 conversation texts in English; answers, names
and item texts in English, German and French, which the tables hold although the game shows English).

| Kind | Drawn by | Box | Grows? | Wraps, scrolls | Longest at 100 / 125 / 150 % | Decision |
|---|---|---|---|---|---|---|
| Conversation text | `dialogue.rs`, `entry_draw` | 780 wide, 5 lines | yes, the screen under it is free down to the HUD (y 665) | wraps (16 lines at most), pages by click | 8 / 8 / 10 lines in the width a 1024 screen allows; 122 / 188 / 585 texts over 5 lines | grow the panel and wrap; page as before |
| Answers | same | 754 wide, 4 lines | with the panel | wrap, arrows scroll | 2 / 2 / 3 lines | the same |
| Message on screen | `ui_core.rs`, `hud_draw_message` | bar over the screen, 1 line, 67 characters at most | yes | no | 1043 / 1304 / 1565 wide: too wide for 1024 | wrap, the bar grows |
| Chain message | `hud_draw_chain_message` | 15 characters | free | no | fits | scale, keep inside the right edge |
| Tooltip | `ui_core.rs`, `ui_tooltip_set` | made from the text, 63 characters | yes | no | up to 1043 wide in theory | scale; wrap when wider than the screen |
| Message box | `ui_core.rs`, message box | 469 x 264, text 448 wide, 255 characters | picture, can be stretched | wraps | same lines when the whole box grows | grow the whole box: 704 x 396 fits every screen |
| Choice list | `ui_core.rs`, choice popup | made from its rows (16 at most) | yes | no | 16 rows x 36 = 576 high | scale, or the largest step that fits |
| Item window | `inventory.rs`, `item_info_popup_*` | picture, 467 wide, 13 lines | no (fixed art) | wrapped by `ring_format_info`, scroll bar | description alone 13 / 16 / 19 lines | wrap again for the size, fewer lines on a page, scroll |
| Item comparison (round 20) | `item_compare.rs` | made from its rows; four smaller steps when there is no room | yes | no | more than the screen with the longest | try the larger step first, then the smaller ones |
| Journal, description | `side_screens.rs` | 920 wide, 10 lines | no (fixed art) | wraps, scroll bar | fits by scrolling | wrap, fewer lines on a page |
| Journal, quest list | same | 406 wide, 10 rows | no | no, cut at the edge | widest name 592 (English), 630 (German): cut already at 100 | leave: larger would cut 43 (125) or 60 (150) of the names |
| Assess window | same | picture | no | lines made with `\n`, scroll bar | short lines | scale, fewer lines on a page |
| Tutorial box | same | 768 wide, as high as its lines | yes | wraps, 16 lines | short | grow |
| Speech over a character's head | `char_records/game.rs` (wraps, 400 wide, 5 lines), `render_scene.rs` (draws) | made from the text | yes | wraps, 5 lines | rest of the text is dropped after 5 lines | wrap width grows by the same factor (same lines), half the screen at most |
| Numbers and words over a head | `render_scene.rs`, `draw_float_text` | none | free | no | short | scale |
| Loot names (round 20) | `loot_names.rs` | made from the text | yes | places itself | short | multiply its own scale |
| Labels on buttons, numbers in fixed fields, lists of the inventory, shops, skills, spells and saves, settings pages, automap labels, credits | many | fixed | no | - | - | leave |

### How to draw

One scope in `gr2d.rs` holds the size. The function of each kind enters it, and `rs_gr2d_string`, `get_string_size`, `get_font_height`, `split_str`, `font_fit_string`
and `font_center_x` all follow it, so measuring and drawing cannot differ. Outside a scope, and always at 100, they take the original path.

Larger font or scaled quads: the 1024 layout already uses the largest font, so only scaled quads (or the texture
pack's 2x and 4x atlases, which work through the nominal sizes) can help there. In the 640 and 800 layouts the next font is 1.25 and 1.6 times as high. Compared
at 150 % (**Observed**, 2026-12-29, the same text from a build without the larger font): the game's own larger font is slightly crisper, so it is used there.

## Design as built

- `text_size.rs`: the pure decisions (sizes, which font, the cut of a glyph, wrapping, one-line fit, speech, the conversation's panel) and the key. `Scope` sets the
  size for the text drawn or measured while it lives; everything else in `gr2d.rs` takes the original path. At 100 no scope changes anything and no font is loaded.
- The game packs the glyphs of a font edge to edge. Scaled, a neighbour showed as a thin line beside a letter (**Observed**). So at 125 and 150 the glyphs are put one
  pixel apart in the atlas and the green end columns of some glyphs are cleared. Not with `[Experimental] HiResInterface`: those atlases are drawings of the original packing.
- Conversation: the whole panel grows about its middle, on wide screens over the layout's edge; lines, answers, arrows and the close button move with it. It scrolls in the
  original's time.
- One line that cannot wrap (an item's name, a quest's title) takes as much of the size as fits. A choice list that would leave the screen takes the largest step that fits.
- Speech over a head must keep five lines in the top third of the screen. At 640x480 that leaves no room, so speech stays at the original size there.
- Left as they are: quest lists, button labels, fields with numbers, lists of the inventory, shops, skills, spells and saves, the settings pages.

## Evidence (2026-12-29)

| Check | Result |
|---|---|
| At 100 against the base commit, 17 scenarios (conversations, item window, inventory, journal, shop, status, pickup, hot buttons, assess, menu, settings, speech): state trace, renderer calls, OpenGL calls, picture hash every 30 frames, files opened | the same in 16; in `settings-mouse` only the state is the same: the settings page has one row more and the scenario's fixed clicks land one row off |
| The number of `glDeleteTextures(0)` calls in the load frame | 2 instead of 3 now and then, in the base exe too (1 of 20 short runs): not from this change |
| At 150 against the base, state trace, the same 17 | the same in 15; the two that differ do so at a click at a fixed place in a conversation, where the lines have moved |
| Clicks on the first and second answer and on "more", at 640x480, 800x600, 1024x768, 1366x768, each at 100, 125, 150 | all hit what is drawn there |
| Scroll arrows (seven answers, from a changed table in the test folder), 640x480 and 1024x768 at 150 | scroll down to the end and up again. An answer that is partly outside cannot be picked, in the base exe too |
| The longest conversation (Zhimin) at 150, 1024x768, walked to its end | no text outside the panel |
| Message box Yes and choice list Info at 125 and 150; the wheel in the item and assess windows at 150 | work |
| Window 1500x900 with a 1024x768 game | the click hits |
| Vulkan with validation, plain, `Antialiasing=4`, `RenderScale` 0.5 and 2 (conversation, 100 and 150) | 0 messages, equal state traces |
| Cargo tests | 466 pass; nine planted faults (one per decision) each made a test fail. Two were missed at first (wrapping, the panel's right edge): the tests were made stricter |

**Frame time: not settled.** Three measurements (100 against 150, a conversation open, 2560x1440, OpenGL, Intel Arc 140V, three runs each) gave +0.7, -1.0 and +0.4 ms a frame, each less than
its own spread (1.5 to 25 ms). A build ran during the first two; the third saw no compiler, but its runs still went from 1.8 to 6.2 ms. Repeat it on a quiet machine.

## With InterfaceScale above 100 (2026-12-29, follow-up)

The fault (**Observed**): with `InterfaceScale=133` and `TextSize=150` the conversation left both sides of the screen and covered the HUD's top. Its panel was laid out once, when
the interface's pictures are loaded, for the game's 768 lines; play is then drawn in a smaller space (`features/play_space.rs`, 1028x578 here). The rule now: nothing leaves
the screen or covers the HUD; where there is no room, the text grows less, never below 100 %.

| Box | In play's space |
|---|---|
| Conversation (lines, answers, arrows, clicks, scrolling) | laid out for that space; the largest factor that ends 4 lines above the HUD: 1.40 at 16:9 / 133 %, 1.20 at 21:9 / 150 % for `TextSize=150`; 125 always fits at 16:9 |
| Message box | always the full size (396 lines at 150; the smallest space leaves 399), higher than the middle where it would cover the HUD |
| Tutorial | the largest of steps of 5 % in which the page ends above the HUD |
| Speech over a head | `speech_factor` would leave 100 % there, so each text has the factor its own width and lines leave it in half the width and a third of the height |
| Item window, comparison, choice lists of the inventory, journal | not in play's space: as before |
| Assess (fixed picture, scrolls), message bar, tooltips, loot names, numbers over heads | nothing to change |

| Check | Result |
|---|---|
| Against ee588b7a at 1366x768, five scenarios (a conversation with a click; message, message box and tutorial; speech; loot names; tooltip, choice list and item window), at text/interface 100/100, 100/133, 125/100, 150/100 | all 20 the same: state (without the `# cost` lines), renderer calls, OpenGL calls, picture hash every 30 frames |
| Cargo tests over 16:9 at 110, 125, 133; 16:10 at 110, 120; 21:9 at 110, 125, 150; 32:9 at 150; each with 125 and 150 | pass; four planted faults (no limit, the name's line forgotten, room over the HUD, a box not moved up) each failed |
| Looked at: 16:9 / 133 with 125 and 150, 16:10 / 120 with 150, 21:9 / 150 with 150 | all on the screen, HUD free. A tooltip of the HUD lies over the HUD, as in the original |
| Clicks at 16:9 / 133 / 150: an answer, "more", the message box's No, a tutorial page. Zhimin, 16 pages, there and at 21:9 / 150 / 150 | hit; no text outside the panel |
| Vulkan with validation, 133 and 150, two scenarios | 0 errors, 0 warnings |
| `HiResInterface=1`, `TextSize=150`, 2560x1440, without the texture pack | works; the thin lines are back, faintly, because the glyphs are not moved apart then |

A message on the screen can lie over the title of a message box at 21:9 / 150 / 150 until it fades (4 s).

**Thin lines at 100** (looked at only, nothing changed): the usual setup (Auto, 768 lines) shows them too in 1080 and 1440 high windows, faintly. With the glyphs moved apart at
100 as well (an exe built for this only) they are gone. 3,853 to 9,838 pixels of a picture change, by at most 38 to 49 of 255; in an unscaled window (1366x768) none does and the picture
hashes are the same. The state is the same; the renderer and OpenGL traces differ everywhere (other texture coordinates, another font atlas).

*Applied by the lead, 2026-12-29:* always on, not with `HiResInterface`. **Observed**, r21m6 against r21m7, `conversation-merden`: 0 pixels differ at 1366x768 (OpenGL, Vulkan) and 1024x768 (OpenGL); 3,245 at 1920x1080 and 5,727 at 2560x1440 (at most 46 of 255); state equal.
Every OpenGL and renderer trace with text differs from earlier builds since then.

## Not checked

- The assess window through the Assess skill: no scenario has ever opened it. It was opened with the agent (`interface_set_screen`), on Joseph.
- German and French were only measured (step 0), not seen: the game shows English.
- Every item's window by eye. The text buffer of 512 bytes is **Inferred** to be enough: wrapping replaces spaces and adds no characters.
- 800x600 by eye for anything but the conversation; the chain message; the tutorial at 125.
- The texture pack's own font atlases at 125 and 150. `HiResInterface=1` without the pack was run (below); with it, thin lines beside letters are possible (**Inferred**).
- With both keys: the list after a death (only its place is in a unit test; no scenario reached it), the chain message, a real 21:9 or 16:10 monitor.
- The message bar at 150 can touch the camera mode's label at the top right.
- `stealth-skills` could not be compared: it crashes the base exe too (3 of 3 runs). Corrected 2026-12-29: no new fault. In a small window its fixed click misses Flece,
  so Joseph sneaks, who does not have the animations: a known fault of the original (`ai_move.md`).
