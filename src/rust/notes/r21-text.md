# Round 21, text: larger text (`[Display] TextSize`)

`[Display] TextSize` = 100 (default, the original), 125 or 150. Read once at the start of the game. Status: step 0 written on 2026-12-29, before any code.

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

Larger font or scaled quads (**Inferred** until the pictures are compared): the 1024 layout already uses the largest font, so only scaled quads (or the texture
pack's 2x and 4x atlases, which work through the nominal sizes) can help there. In the 640 and 800 layouts the next font is 1.25 and 1.6 times as high.
