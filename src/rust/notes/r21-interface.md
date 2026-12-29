# Round 21, lane interface: an interface larger than 100 % on wide screens (2026-12-29)

## Step 0: can play use a smaller coordinate space?

**The question.** The game resolution is only a coordinate space; the output map scales it into the window. Can play use, say, 1024x576 while the full
panels, side panels and menus keep their 1024x768?

**The answer: not with one fixed resolution; yes, if the space changes with the screen.** (Observed in the code.)

- `gr_set_clip` cuts every clip to `gr_screen.max_w` x `max_h`. In a fixed 1024x576 game no call can draw lines 576 to 767 of a panel, so a second
  transform behind the clip would be needed for every 2D call, every read-back (thumbnails) and the models in the panels.
- What reads the size: `gr2d.rs` (clips, fades, `gr_screen_width/height`), the back ends' viewport and clip projection, `host_display` (`compute_map`, the
  mouse, captures), the 3D view (`interface_set_view_clip`), and the interface through the wrappers in `features/widescreen.rs`. All read it when they draw,
  except: `gr_screen.aspect` (set once; the shape does not change here), the shift of `widescreen.rs` (computed once), the loading bar's corners (computed
  at the start) and the mouse (positions of the frame before).
- Both renderers turn a viewport into window pixels when they draw, so the picture keeps the window's resolution in any space.

**Chosen:** the game keeps its own space (1366x768 at 16:9), and `features/play_space.rs` changes `gr_screen.max_w/max_h` to a smaller space of the same
shape while play shows only the HUD, a conversation, the pickup, assess or play menu box (screens 0, 13, 4, 20, 9). Everything else gets the game's own space:
menus, full and side panels, settings pages, cutscenes, the script editor, loading, movies.

**Weighed and not taken:** a second transform for 2D only (every wrapper, the clips, the models and the text sizes would need it); a fixed smaller
resolution with panels drawn smaller (above); larger HUD pictures (each screen's layout and hit tests are numbers in the code).

**Consequence.** The smaller space has fewer than 768 lines, so one shift for the whole layout no longer does: the conversation starts at line 6, the HUD
ends at line 768. Each part has a place (`Place`): bottom, top, middle. A side panel needs the 768 lines, so the HUD is at 100 % while one is open.
