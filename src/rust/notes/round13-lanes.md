# Round 13: the functions of each lane (stage 1, 2026-12-21)

From the round 12 census (`R12\lead\rust12.tsv`, `cpp-census.mjs` on the merged --rust build) and its caller lists, split by
`R13\loose\lanes.mjs` and windowed by `R13\loose\gen13.mjs` (commit c9e65c88 on the loose branch). A lane owns exactly these functions.

| Lane | Functions | Instructions |
|---|---|---|
| listbox | 56 | 3371 |
| editor_files | 54 | 4950 |
| editor_windows | 42 | 5683 |
| editor_world | 43 | 4678 |
| **together** | **195** | **18682** |

Not windowed, on purpose: `script_editor_pick::operator=` (36 instructions; the implicit copy assignment, inline in
`script_editor_handle_input`: editor_world writes the copy in Rust), the 13 list box members nothing calls (`is_entry_bottom_visible`,
`set_indent`, `set_wrap_indent`, `set_line_spacing`, `set_tooltip`, `remove_by_text`, `scroll_page_right/left`, `get_h/vscroll_fraction`,
`set_h/vscroll_fraction`, `is_empty`: unreachable in the plain build too), and the static helper `listbox_delete_entry` (the MODERN_BUILD
delete of an entry; the list box lane writes its Rust form inside its callers).

## How the slots work (all four lanes)

- **Windows.** Each function's signature line is renamed under `RUST_<LANE>`: a free function becomes `cpp_<name>`, a member
  `<class>_<suffix>_cpp::cpp_<name>` (suffix lb, ef, ew, eo), a constructor or destructor body `<class>_lb_cpp::cpp_ctor()` / `cpp_dtor()`. The
  reference classes are in `include/engine/rust/<lane>_rust.h`. The `#ifdef` stands above the `// 0x` comment (the sweep needs the comment
  right above the signature); the strict sweep of the ten units is 0 lost.
- **Glue.** `modern/rust_<lane>.cpp` defines every public name again and today forwards to the C++ (`return cpp_<name>(...)`). Port one
  function at a time: make its line call `rs_<lane>_<name>` (and in `RUST_<LANE>_CHECK` both sides, rust_glue.h). A function you have
  not ported keeps forwarding, so the exe always links and plays.
- **Calls between lanes and to the C++.** `src/rust/pathfinding/src/editor_shared.rs` declares all 191 windowed
  functions (not the four constructors and destructors) by their mangled C++ names: a Rust call or a stored callback reaches the public name, that is
  the owning lane's glue, which runs the C++ or the Rust. A callback stored by Rust is then the same address the C++ stores (create_ui's 70 or so
  callbacks: compare them as addresses). Pointers are untyped there; cast in your module. Add other C++ names in your own module, not in
  editor_shared.rs (helper_b and the lead merge it).
- **Data.** The editor's globals have no `static`, so the Rust reaches them by their plain names (`extern "C" { static mut x: T; }`). Moving the
  161 objects and the 127 start-up functions is a later step of the same lanes (plan); start-up order: helper_b's device.
- **The input.** In `--rust` the Rust `input_os` module owns `input_drain_events`; helper_b adds its `ui_process` call (job1-editor-input,
  e0ac693b, agent mode only). Merge it before any editor scenario on `--rust`: without it the windows get no input.
- **The editor runs only in `editor-test`** (common rules). The list box runs everywhere: the load screen (state 8), the debug states screen, two
  multiplayer screens; `ui_gadget-loadgame.txt` and `writer-states-loadgame.txt` open it.

## Shared functions (called from another lane)

| Function | Lane | Instructions | Called from |
|---|---|---|---|
| `ui_listbox::get_view_width` | listbox | 5 | C++ rust_ui_widgets: `ui_widgets_cb_lb_view_width` |
| `ui_listbox::get_content_height` | listbox | 2 | C++ rust_ui_widgets: `ui_widgets_cb_lb_content_height` |
| `ui_listbox::get_content_width` | listbox | 2 | C++ rust_ui_widgets: `ui_widgets_cb_lb_content_width` |
| `ui_listbox::recalc_content_size` | listbox | 27 | editor_files: `script_editor_action_up_cb`, `script_editor_action_down_cb` |
| `ui_listbox::set_hscroll` | listbox | 14 | editor_files: `script_editor_delete_action_cb` |
| `ui_listbox::set_vscroll` | listbox | 217 | editor_files: `script_editor_delete_action_cb`, `script_editor_script_name_cb`; editor_windows: `script_editor_ambient_name_cb`, `script_editor_door_sound_inputbox_cb`, `script_editor_door_key_cb`, `script_editor_door_item_cb`, `script_editor_level_item_cb` |
| `ui_listbox::process` | listbox | 254 | C++ unnamed_listbox_0x52ca60: `vtable for ui_listbox` |
| `ui_listbox::select_entry` | listbox | 28 | C++ unnamed_mlayout_0x43f9d0: `state6_enter`; editor_files: `script_editor_add_action_cb`, `script_editor_action_up_cb`, `script_editor_action_down_cb`, `script_editor_script_name_cb`; editor_windows: `script_editor_ambient_name_cb`, `script_editor_door_sound_inputbox_cb`, `script_editor_door_key_cb`, `script_editor_door_item_cb`, `script_editor_level_item_cb`, `script_editor_list_ambient_sounds`, `script_editor_fill_action_lists` |
| `ui_listbox::dtor` | listbox | 23 | C++ unnamed_listbox_0x52ca60: `vtable for ui_listbox` |
| `ui_listbox_text_entry::set_text` | listbox | 24 | C++ unnamed_listbox_0x52ca60: `vtable for ui_listbox_text_entry` |
| `ui_listbox_entry::set_font` | listbox | 3 | editor_windows: `script_editor_create_ui`, `script_editor_list_ambient_sounds`, `script_editor_list_door_sounds`, `script_editor_fill_action_list`, `script_editor_fill_action_lists`; editor_files: `script_editor_add_action_cb`, `script_editor_list_scripts` |
| `ui_listbox_entry::set_text` | listbox | 2 | C++ unnamed_listbox_0x52ca60: `vtable for ui_listbox_entry` |
| `ui_listbox::create` | listbox | 83 | C++ unnamed_mlayout_0x43f9d0: `state6_enter`; editor_windows: `script_editor_create_ui`; C++ rust_visibility_states: `rs_visibility_states_cb_listbox_create` |
| `ui_listbox::get_selected` | listbox | 2 | C++ unnamed_mlayout_0x43f9d0: `state6_listbox_cb`; editor_world: `script_editor_update_buttons`; editor_files: `script_editor_new_ok_cb`, `script_editor_new_listbox_cb`, `script_editor_load_listbox_cb`; editor_windows: `script_editor_ambient_listbox_cb`, `script_editor_choice_ok_cb`, `script_editor_choice_listbox_cb`, `script_editor_door_sound_radio_cb`, `script_editor_door_sound_listbox_cb`, `script_editor_door_key_listbox_cb`, `script_editor_door_ok` |
| `ui_listbox::select_by_data` | listbox | 43 | C++ unnamed_mlayout_0x43f9d0: `state6_button_cb`; editor_windows: `script_editor_create_ui`, `script_editor_mode_button_cb`, `script_editor_fill_action_list`, `script_editor_fill_action_lists`; editor_world: `script_editor_on_new` |
| `ui_listbox::select_by_text` | listbox | 61 | editor_windows: `script_editor_show_level_item`, `script_editor_list_door_sounds`; C++ rust_visibility_states: `rs_visibility_states_cb_listbox_select_by_text` |
| `ui_listbox::find_by_text` | listbox | 28 | C++ rust_visibility_states: `rs_visibility_states_cb_listbox_find_by_text` |
| `ui_listbox::clear_selection` | listbox | 2 | editor_files: `script_editor_script_name_cb`; editor_windows: `script_editor_ambient_name_cb`, `script_editor_door_sound_inputbox_cb`, `script_editor_door_key_cb`, `script_editor_door_item_cb`, `script_editor_level_item_cb`, `script_editor_show_level_item`, `script_editor_list_door_sounds` |
| `ui_listbox::add_entry` | listbox | 161 | C++ unnamed_mlayout_0x43f9d0: `state6_enter`; editor_windows: `script_editor_create_ui`, `script_editor_list_ambient_sounds`, `script_editor_list_door_sounds`, `script_editor_fill_action_list`, `script_editor_fill_action_lists`; editor_files: `script_editor_add_action_cb`, `script_editor_list_scripts`; C++ rust_visibility_states: `rs_visibility_states_cb_listbox_add_entry` |
| `ui_listbox::clear` | listbox | 50 | editor_windows: `script_editor_create_ui`, `script_editor_list_ambient_sounds`, `script_editor_list_door_sounds`, `script_editor_fill_action_list`, `script_editor_fill_action_lists`; editor_world: `script_editor_update_buttons`, `script_editor_clear_selection`; editor_files: `script_editor_add_action_cb`, `script_editor_list_scripts`; C++ rust_visibility_states: `rs_visibility_states_cb_listbox_clear` |
| `ui_listbox::draw` | listbox | 324 | C++ unnamed_listbox_0x52ca60: `vtable for ui_listbox` |
| `ui_listbox::set_sorted` | listbox | 7 | editor_windows: `script_editor_fill_action_lists`; editor_files: `script_editor_apply_action_params` |
| `editor_dialog_init` | editor_files | 43 | C++ rust_main_loop: `rs_main_loop_cb_editor_dialog_init` |
| `editor_dialogs_free_closed` | editor_files | 34 | C++ rust_game_misc: `game_misc_cb_editor_dialogs_free_closed` |
| `script_editor_no_window_open` | editor_world | 26 | C++ rust_input_os: `input_os_c_script_editor_no_window_open` |
| `script_editor_frame` | editor_world | 268 | C++ rust_main_loop: `rs_main_loop_cb_script_editor_frame` |
| `script_editor_close` | editor_files | 45 | editor_world: `script_editor_frame` |
| `script_editor_create_ui` | editor_windows | 2504 | editor_world: `script_editor_frame` |
| `script_editor_on_pos_ori` | editor_world | 32 | editor_windows: `script_editor_create_ui` |
| `script_editor_on_new` | editor_world | 77 | editor_windows: `script_editor_create_ui` |
| `script_editor_on_delete` | editor_world | 364 | editor_windows: `script_editor_create_ui` |
| `script_editor_save_button_cb` | editor_files | 18 | editor_windows: `script_editor_create_ui` |
| `script_editor_on_load` | editor_files | 18 | editor_windows: `script_editor_create_ui` |
| `script_editor_on_pause` | editor_world | 19 | editor_windows: `script_editor_create_ui` |
| `script_editor_on_time_back` | editor_world | 26 | editor_windows: `script_editor_create_ui` |
| `script_editor_name_inputbox_cb` | editor_world | 21 | editor_windows: `script_editor_create_ui` |
| `script_editor_on_prev_next` | editor_world | 29 | editor_windows: `script_editor_create_ui` |
| `script_editor_cutscene_button_cb` | editor_files | 27 | editor_windows: `script_editor_create_ui` |
| `script_editor_sync_cutscene_button` | editor_files | 10 | editor_windows: `script_editor_create_ui` |
| `script_editor_add_action_cb` | editor_files | 67 | editor_windows: `script_editor_create_ui` |
| `script_editor_delete_action_cb` | editor_files | 30 | editor_windows: `script_editor_create_ui` |
| `script_editor_action_up_cb` | editor_files | 54 | editor_windows: `script_editor_create_ui` |
| `script_editor_action_down_cb` | editor_files | 56 | editor_windows: `script_editor_create_ui` |
| `script_editor_change_cb` | editor_files | 12 | editor_windows: `script_editor_create_ui` |
| `script_editor_edit_button_cb` | editor_files | 210 | editor_windows: `script_editor_create_ui` |
| `script_editor_new_ok_cb` | editor_files | 17 | editor_windows: `script_editor_create_ui` |
| `script_editor_new_cancel_cb` | editor_files | 16 | editor_windows: `script_editor_create_ui` |
| `script_editor_new_listbox_cb` | editor_files | 18 | editor_windows: `script_editor_create_ui` |
| `script_editor_action_window_cb` | editor_files | 30 | editor_windows: `script_editor_create_ui` |
| `script_editor_save_name_cb` | editor_files | 64 | editor_windows: `script_editor_create_ui` |
| `script_editor_save_kind_radio_cb` | editor_files | 48 | editor_windows: `script_editor_create_ui` |
| `script_editor_save_ok_cb` | editor_files | 22 | editor_windows: `script_editor_create_ui` |
| `script_editor_save_cancel_cb` | editor_files | 14 | editor_windows: `script_editor_create_ui` |
| `script_editor_script_name_cb` | editor_files | 100 | editor_windows: `script_editor_create_ui` |
| `script_editor_load_listbox_cb` | editor_files | 30 | editor_windows: `script_editor_create_ui` |
| `script_editor_load_kind_radio_cb` | editor_files | 11 | editor_windows: `script_editor_create_ui` |
| `script_editor_load_ok_cb` | editor_files | 17 | editor_windows: `script_editor_create_ui` |
| `script_editor_load_cancel_cb` | editor_files | 14 | editor_windows: `script_editor_create_ui` |
| `script_editor_params_window_cb` | editor_files | 62 | editor_windows: `script_editor_create_ui` |
| `script_editor_params_ok_cb` | editor_files | 95 | editor_windows: `script_editor_create_ui` |
| `script_editor_params_cancel_cb` | editor_files | 13 | editor_windows: `script_editor_create_ui` |
| `script_editor_clear_selection` | editor_world | 31 | editor_windows: `script_editor_create_ui` |
| `navpoint_set_name` | editor_world | 53 | editor_windows: `script_editor_create_ui`; editor_files: `script_editor_apply_action_params` |
| `script_editor_set_status` | editor_world | 8 | editor_files: `script_create`, `script_save` |
| `script_editor_store_string` | editor_files | 42 | editor_world: `script_editor_handle_input` |
| `script_action_format` | editor_files | 104 | editor_world: `script_editor_handle_input`; editor_windows: `script_editor_fill_action_list` |
| `script_editor_show_selection_panel` | editor_world | 73 | editor_files: `script_editor_cutscene_button_cb`, `script_editor_apply_action_params` |
| `script_editor_show_creature_info` | editor_windows | 53 | editor_world: `script_editor_handle_input` |
| `script_editor_show_level_item` | editor_windows | 40 | editor_world: `script_editor_handle_input` |
| `script_editor_list_ambient_sounds` | editor_windows | 182 | editor_world: `script_editor_handle_input` |
| `script_editor_list_door_sounds` | editor_windows | 257 | editor_world: `script_editor_handle_input` |
| `script_editor_show_door_lock` | editor_windows | 102 | editor_world: `script_editor_handle_input` |
| `script_editor_fill_action_list` | editor_windows | 159 | editor_files: `script_editor_cutscene_button_cb`, `script_editor_delete_action_cb`, `script_create`; editor_world: `script_editor_show_selection_panel` |
| `script_editor_fill_action_lists` | editor_windows | 406 | editor_world: `script_editor_update_buttons`; editor_files: `script_editor_change_cb` |
| `script_editor_focus_selection` | editor_world | 57 | editor_files: `script_editor_apply_action_params` |
| `sound_emitter_get_sound` | editor_world | 8 | editor_windows: `script_editor_list_ambient_sounds`; editor_files: `script_write_level_table` |
| `sound_emitter_get_repeat_delay` | editor_world | 8 | editor_windows: `script_editor_list_ambient_sounds`; editor_files: `script_write_level_table` |
| `ui_button::set_latched` | editor_world | 7 | editor_files: `script_editor_new_cancel_cb`; editor_windows: `script_editor_fill_action_lists` |
| `ui_button::toggle_latched` | editor_world | 2 | editor_files: `script_editor_cutscene_button_cb` |
| `ui_button::is_latched` | editor_world | 7 | editor_files: `script_editor_store_string`, `script_editor_show_script_dialog`, `script_editor_action_type_allowed`, `script_create`; editor_windows: `script_editor_fill_action_list`, `script_editor_fill_action_lists` |
| `ui_window::find_gadget_by_id` | editor_world | 15 | editor_files: `editor_dialog_handle_event`; editor_windows: `script_editor_ambient_field_cb`, `script_editor_door_field_cb`, `script_editor_door_lock_value_cb` |

## listbox: 56 functions, 3371 instructions

The class `ui_listbox` (vtable slots dtor, process, draw), `ui_listbox_entry` and `ui_listbox_text_entry`. C++ keeps owning every list box object
and its vtable (the device of ui_gadget, round 7). Callers outside the editor: the load screen (`game/unnamed_states_0x431870.cpp`, Rust module
visibility_states calls it through its shims), `game/unnamed_mlayout_0x43f9d0.cpp` (debug states screen), two multiplayer screens (C++ until round 15):
keep every public name. `ui_slider::create_scrollbar` (ui_widgets, Rust) stores the scroll bars into the list box. Then the leftovers the plan gives
this lane: `Character::Character`, `Character::~Character` (game/living_entity.cpp), `obj::~obj` (game/objects.cpp) and the implicit
`conversation_controller::~conversation_controller` (game/conversationctl.cpp): not windowed in stage 1 (they run as start-up and exit code of the
character pool and of `conversation_active`; window them with helper_b's start-up device, and `obj::~obj` with object_life's `OL_REF_*`).
The ten small accessors round 12 left (`console_saves_cmdline_head` ...) are glue accessors of static data: they go with the data half.

| Unit | Function | Instructions | Window | Called from |
|---|---|---|---|---|
| unnamed_listbox_0x52ca60 | `ui_listbox::draw()` | 324 | ui_listbox_lb_cpp::cpp_draw | vtable for ui_listbox |
| unnamed_listbox_0x52ca60 | `ui_listbox::process(int)` | 254 | ui_listbox_lb_cpp::cpp_process | vtable for ui_listbox |
| unnamed_listbox_0x52ca60 | `ui_listbox::scroll_page_down()` | 231 | ui_listbox_lb_cpp::cpp_scroll_page_down | select_page_down |
| unnamed_listbox_0x52ca60 | `ui_listbox::set_vscroll(int, bool)` | 217 | ui_listbox_lb_cpp::cpp_set_vscroll | script_editor_delete_action_cb, script_editor_script_name_cb, script_editor_ambient_name_cb, script_editor_door_sound_inputbox_cb, ... |
| unnamed_listbox_0x52ca60 | `ui_listbox::snap_scroll_bottom(int)` | 204 | ui_listbox_lb_cpp::cpp_snap_scroll_bottom | set_vscroll |
| unnamed_listbox_0x52ca60 | `ui_listbox::scroll_page_up()` | 167 | ui_listbox_lb_cpp::cpp_scroll_page_up | select_page_up |
| unnamed_listbox_0x52ca60 | `ui_listbox::add_entry(char const*, int, int, int, int)` | 161 | ui_listbox_lb_cpp::cpp_add_entry | state6_enter, script_editor_create_ui, script_editor_add_action_cb, script_editor_list_ambient_sounds, ... |
| unnamed_listbox_0x52ca60 | `ui_listbox::snap_scroll_top(int)` | 158 | ui_listbox_lb_cpp::cpp_snap_scroll_top | set_vscroll |
| unnamed_listbox_0x52ca60 | `ui_listbox::scroll_line_up()` | 143 | ui_listbox_lb_cpp::cpp_scroll_line_up | sync_scrollbars, process, select_prev |
| unnamed_listbox_0x52ca60 | `ui_listbox::sync_scrollbars()` | 111 | ui_listbox_lb_cpp::cpp_sync_scrollbars | process |
| unnamed_listbox_0x52ca60 | `ui_listbox::scroll_line_down()` | 97 | ui_listbox_lb_cpp::cpp_scroll_line_down | sync_scrollbars, process, select_next |
| unnamed_listbox_0x52ca60 | `ui_listbox::select_next()` | 95 | ui_listbox_lb_cpp::cpp_select_next | process |
| unnamed_listbox_0x52ca60 | `ui_listbox::remove_entry(ui_listbox_entry*)` | 92 | ui_listbox_lb_cpp::cpp_remove_entry | add_entry |
| unnamed_listbox_0x52ca60 | `ui_listbox::select_prev()` | 88 | ui_listbox_lb_cpp::cpp_select_prev | process |
| unnamed_listbox_0x52ca60 | `ui_listbox::relayout_dirty()` | 87 | ui_listbox_lb_cpp::cpp_relayout_dirty | process, draw |
| unnamed_listbox_0x52ca60 | `ui_listbox_entry::wrap_text(int, int, int (*)(int, int))` | 83 | ui_listbox_entry_lb_cpp::cpp_wrap_text | layout_entry, relayout_dirty, add_entry, draw |
| unnamed_listbox_0x52ca60 | `ui_listbox::create(ui_element*, int, int, int, int, int, int, int, int, bool)` | 83 | ui_listbox_lb_cpp::cpp_create | state6_enter, script_editor_create_ui, rs_visibility_states_cb_listbox_create |
| unnamed_listbox_0x52ca60 | `ui_listbox::select_page_down()` | 76 | ui_listbox_lb_cpp::cpp_select_page_down | process |
| unnamed_listbox_0x52ca60 | `ui_listbox::select_page_up()` | 67 | ui_listbox_lb_cpp::cpp_select_page_up | process |
| unnamed_listbox_0x52ca60 | `ui_listbox::select_by_text(char const*, bool)` | 61 | ui_listbox_lb_cpp::cpp_select_by_text | script_editor_show_level_item, script_editor_list_door_sounds, rs_visibility_states_cb_listbox_select_by_text |
| unnamed_listbox_0x52ca60 | `ui_listbox::clear()` | 50 | ui_listbox_lb_cpp::cpp_clear | script_editor_create_ui, script_editor_update_buttons, script_editor_add_action_cb, script_editor_clear_selection, ... |
| unnamed_listbox_0x52ca60 | `ui_listbox::select_by_data(int, bool)` | 43 | ui_listbox_lb_cpp::cpp_select_by_data | state6_button_cb, script_editor_create_ui, script_editor_mode_button_cb, script_editor_on_new, ... |
| unnamed_listbox_0x52ca60 | `ui_listbox::entry_at(int, int, bool)` | 32 | ui_listbox_lb_cpp::cpp_entry_at | process, select_prev, select_next, select_page_up, ... |
| unnamed_listbox_0x52ca60 | `ui_listbox::select_entry(ui_listbox_entry*, bool)` | 28 | ui_listbox_lb_cpp::cpp_select_entry | state6_enter, script_editor_add_action_cb, script_editor_action_up_cb, script_editor_action_down_cb, ... |
| unnamed_listbox_0x52ca60 | `ui_listbox::find_by_text(char const*)` | 28 | ui_listbox_lb_cpp::cpp_find_by_text | select_by_text, rs_visibility_states_cb_listbox_find_by_text |
| unnamed_listbox_0x52ca60 | `ui_listbox_entry::line_at_y_with_spacing(int)` | 27 | ui_listbox_entry_lb_cpp::cpp_line_at_y_with_spacing | scroll_line_down, scroll_line_up |
| unnamed_listbox_0x52ca60 | `ui_listbox::recalc_content_size()` | 27 | ui_listbox_lb_cpp::cpp_recalc_content_size | script_editor_action_up_cb, script_editor_action_down_cb, relayout_dirty, add_entry, ... |
| unnamed_listbox_0x52ca60 | `ui_listbox_entry::line_at_y(int)` | 26 | ui_listbox_entry_lb_cpp::cpp_line_at_y | scroll_line_up |
| unnamed_listbox_0x52ca60 | `ui_listbox::ui_listbox()` | 25 | ui_listbox_lb_cpp::cpp_ctor | ui_listbox |
| unnamed_listbox_0x52ca60 | `ui_listbox_text_entry::set_text(char const*)` | 24 | ui_listbox_text_entry_lb_cpp::cpp_set_text | vtable for ui_listbox_text_entry |
| unnamed_listbox_0x52ca60 | `ui_listbox_entry::line_at_y_or_none(int)` | 24 | ui_listbox_entry_lb_cpp::cpp_line_at_y_or_none | scroll_page_up, scroll_page_down |
| unnamed_listbox_0x52ca60 | `ui_listbox::dtor()` | 23 | ui_listbox_lb_cpp::cpp_dtor | vtable for ui_listbox |
| unnamed_listbox_0x52ca60 | `ui_listbox::entry_at_y(int)` | 18 | ui_listbox_lb_cpp::cpp_entry_at_y | scroll_line_down, scroll_line_up |
| unnamed_listbox_0x52ca60 | `ui_listbox::entry_above(int)` | 17 | ui_listbox_lb_cpp::cpp_entry_above | scroll_line_up |
| unnamed_listbox_0x52ca60 | `ui_listbox_entry::line_bottom(int)` | 16 | ui_listbox_entry_lb_cpp::cpp_line_bottom | scroll_line_down, scroll_line_up |
| unnamed_listbox_0x52ca60 | `ui_listbox::scroll_right()` | 16 | ui_listbox_lb_cpp::cpp_scroll_right | sync_scrollbars, process |
| unnamed_listbox_0x52ca60 | `ui_listbox::scroll_left()` | 16 | ui_listbox_lb_cpp::cpp_scroll_left | sync_scrollbars, process |
| unnamed_listbox_0x52ca60 | `ui_listbox::is_entry_visible(ui_listbox_entry*)` | 15 | ui_listbox_lb_cpp::cpp_is_entry_visible | select_page_up, select_page_down, draw |
| unnamed_listbox_0x52ca60 | `ui_listbox_entry::line_top(int)` | 14 | ui_listbox_entry_lb_cpp::cpp_line_top | scroll_line_up |
| unnamed_listbox_0x52ca60 | `ui_listbox::layout_entry(ui_listbox_entry*, int)` | 14 | ui_listbox_lb_cpp::cpp_layout_entry | relayout_dirty, add_entry, draw |
| unnamed_listbox_0x52ca60 | `ui_listbox::is_entry_fully_visible(ui_listbox_entry*)` | 14 | ui_listbox_lb_cpp::cpp_is_entry_fully_visible | scroll_line_down, scroll_line_up, select_prev, select_next, ... |
| unnamed_listbox_0x52ca60 | `ui_listbox::set_hscroll(int)` | 14 | ui_listbox_lb_cpp::cpp_set_hscroll | script_editor_delete_action_cb, sync_scrollbars, scroll_right, scroll_left, ... |
| unnamed_listbox_0x52ca60 | `ui_listbox_text_entry::ui_listbox_text_entry()` | 9 | ui_listbox_text_entry_lb_cpp::cpp_ctor | ui_listbox_text_entry, add_entry |
| unnamed_listbox_0x52ca60 | `ui_listbox::update_vscrollbar()` | 7 | ui_listbox_lb_cpp::cpp_update_vscrollbar | relayout_dirty, add_entry, remove_entry, clear |
| unnamed_listbox_0x52ca60 | `ui_listbox::update_hscrollbar()` | 7 | ui_listbox_lb_cpp::cpp_update_hscrollbar | relayout_dirty, add_entry, remove_entry, clear |
| unnamed_listbox_0x52ca60 | `ui_listbox_entry::ui_listbox_entry()` | 7 | ui_listbox_entry_lb_cpp::cpp_ctor | ui_listbox_text_entry, ui_listbox_entry, ui_listbox, add_entry |
| unnamed_listbox_0x52ca60 | `ui_listbox::set_sorted(bool)` | 7 | ui_listbox_lb_cpp::cpp_set_sorted | script_editor_fill_action_lists, script_editor_apply_action_params |
| unnamed_listbox_0x52ca60 | `ui_listbox::get_view_width()` | 5 | ui_listbox_lb_cpp::cpp_get_view_width | layout_entry, relayout_dirty, sync_scrollbars, scroll_right, ... |
| unnamed_listbox_0x52ca60 | `ui_listbox::get_view_height()` | 5 | ui_listbox_lb_cpp::cpp_get_view_height | is_entry_visible, is_entry_fully_visible, scroll_line_down, scroll_line_up, ... |
| unnamed_listbox_0x52ca60 | `ui_listbox_entry::set_font(int)` | 3 | ui_listbox_entry_lb_cpp::cpp_set_font | script_editor_create_ui, script_editor_add_action_cb, script_editor_list_ambient_sounds, script_editor_list_door_sounds, ... |
| unnamed_listbox_0x52ca60 | `ui_listbox::get_content_height()` | 2 | ui_listbox_lb_cpp::cpp_get_content_height | update_vscrollbar, clear, ui_widgets_cb_lb_content_height |
| unnamed_listbox_0x52ca60 | `ui_listbox::get_content_width()` | 2 | ui_listbox_lb_cpp::cpp_get_content_width | update_hscrollbar, relayout_dirty, add_entry, remove_entry, ... |
| unnamed_listbox_0x52ca60 | `ui_listbox_entry::set_text(char const*)` | 2 | ui_listbox_entry_lb_cpp::cpp_set_text | vtable for ui_listbox_entry |
| unnamed_listbox_0x52ca60 | `ui_listbox::get_selected()` | 2 | ui_listbox_lb_cpp::cpp_get_selected | state6_listbox_cb, script_editor_update_buttons, script_editor_new_ok_cb, script_editor_new_listbox_cb, ... |
| unnamed_listbox_0x52ca60 | `ui_listbox::clear_selection()` | 2 | ui_listbox_lb_cpp::cpp_clear_selection | script_editor_script_name_cb, script_editor_ambient_name_cb, script_editor_door_sound_inputbox_cb, script_editor_door_key_cb, ... |
| unnamed_listbox_0x52ca60 | `ui_listbox_entry::~ui_listbox_entry()` | 1 | ui_listbox_entry_lb_cpp::cpp_dtor | ~ui_listbox_entry |

## editor_files: 54 functions, 4950 instructions

What reads or writes files (the script, level table and level item writers, Save, Load and their windows), `remove_nav`, and the dialogs that
change scripts: new action, the action window, the parameter window, `script_create`, action up / down / delete, the cutscene script button,
`script_action_format` and `script_editor_store_string`; the message boxes of `game/unnamed_editor_dialogs_0x430bc0.cpp` (`editor_dialog_init` and
`editor_dialogs_free_closed` run every game, from main_loop and game_misc: they must work outside the editor too). Compare the files byte for byte
(`tools/repro/editor-masad.txt`, the editor tester's scenarios). The two C++ fixes of round 12 in `script_write_level_script` (qsort element
size) and `script_write_navpoint` (adding 0.0f against `-0.000000`) must be in the Rust.

| Unit | Function | Instructions | Window | Called from |
|---|---|---|---|---|
| unnamed_editor_dialogs_0x430bc0 | `editor_dialog_show(int, char const*, char const*, int, bool (*)(int, int), bool (*)(int, int), bool (*)(int, int), int)` | 468 | cpp_editor_dialog_show | script_save, script_write_objects |
| unnamed_editor_dialogs_0x430bc0 | `editor_dialog_destroy(editor_dialog*)` | 105 | cpp_editor_dialog_destroy | editor_dialogs_free_closed |
| unnamed_editor_dialogs_0x430bc0 | `editor_dialog_handle_event(int, int)` | 55 | cpp_editor_dialog_handle_event | editor_dialog_show |
| unnamed_editor_dialogs_0x430bc0 | `editor_dialog_init()` | 43 | cpp_editor_dialog_init | rs_main_loop_cb_editor_dialog_init |
| unnamed_editor_dialogs_0x430bc0 | `editor_dialogs_free_closed()` | 34 | cpp_editor_dialogs_free_closed | game_misc_cb_editor_dialogs_free_closed |
| unnamed_script_editor_0x4de0b0 | `script_write_level_script(char const*, bool)` | 548 | cpp_script_write_level_script | script_save_files |
| unnamed_script_editor_0x4de0b0 | `level_items_write_table(char const*)` | 423 | cpp_level_items_write_table | script_save_files |
| unnamed_script_editor_0x4de0b0 | `script_write_objects(File*, Character*, bool)` | 306 | cpp_script_write_objects | script_write_level_script |
| unnamed_script_editor_0x4de0b0 | `script_create()` | 276 | cpp_script_create | script_editor_apply_action_params |
| unnamed_script_editor_0x4de0b0 | `script_write_level_table(char const*, char const*)` | 221 | cpp_script_write_level_table | script_save_files |
| unnamed_script_editor_0x4de0b0 | `script_editor_edit_button_cb(int, int)` | 210 | cpp_script_editor_edit_button_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_apply_action_params()` | 191 | cpp_script_editor_apply_action_params | script_editor_action_window_cb |
| unnamed_script_editor_0x4de0b0 | `script_save_files()` | 159 | cpp_script_save_files | script_editor_save_name_cb, script_editor_save_ok_cb |
| unnamed_script_editor_0x4de0b0 | `script_editor_action_type_allowed(int, Character*)` | 143 | cpp_script_editor_action_type_allowed | script_editor_add_action_cb |
| unnamed_script_editor_0x4de0b0 | `script_remove_redundant_npc_navpoints()` | 136 | cpp_script_remove_redundant_npc_navpoints | cmd_remove_nav |
| unnamed_script_editor_0x4de0b0 | `script_action_format(char*, char*, script_action*, Character*)` | 104 | cpp_script_action_format | script_editor_handle_input, script_editor_params_ok_cb, script_editor_fill_action_list, script_editor_apply_action_params, ... |
| unnamed_script_editor_0x4de0b0 | `script_editor_script_name_cb(int, int)` | 100 | cpp_script_editor_script_name_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_delete_selected_action()` | 99 | cpp_script_editor_delete_selected_action | script_editor_delete_action_cb |
| unnamed_script_editor_0x4de0b0 | `script_write_navpoint(File*, navpoint*)` | 98 | cpp_script_write_navpoint | script_write_level_script |
| unnamed_script_editor_0x4de0b0 | `script_editor_params_ok_cb(int, int)` | 95 | cpp_script_editor_params_ok_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_save(int)` | 80 | cpp_script_save | script_editor_save_name_cb, script_editor_save_ok_cb |
| unnamed_script_editor_0x4de0b0 | `script_editor_add_action_cb(int, int)` | 67 | cpp_script_editor_add_action_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_list_scripts_filter_cb(file_find_node*)` | 65 | cpp_script_editor_list_scripts_filter_cb | script_editor_list_scripts |
| unnamed_script_editor_0x4de0b0 | `script_editor_save_name_cb(int, int)` | 64 | cpp_script_editor_save_name_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_params_window_cb(int, int)` | 62 | cpp_script_editor_params_window_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_show_script_dialog()` | 57 | cpp_script_editor_show_script_dialog | script_editor_save_button_cb |
| unnamed_script_editor_0x4de0b0 | `script_character_uses_navpoint(Character*, navpoint*)` | 56 | cpp_script_character_uses_navpoint | script_remove_redundant_npc_navpoints |
| unnamed_script_editor_0x4de0b0 | `script_editor_action_down_cb(int, int)` | 56 | cpp_script_editor_action_down_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_action_up_cb(int, int)` | 54 | cpp_script_editor_action_up_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_list_scripts()` | 54 | cpp_script_editor_list_scripts | script_editor_on_load, script_editor_load_kind_radio_cb |
| unnamed_script_editor_0x4de0b0 | `script_editor_save_kind_radio_cb(int, int)` | 48 | cpp_script_editor_save_kind_radio_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_close()` | 45 | cpp_script_editor_close | script_editor_frame |
| unnamed_script_editor_0x4de0b0 | `script_editor_store_string(script_action*, char const*)` | 42 | cpp_script_editor_store_string | script_editor_handle_input, script_editor_params_ok_cb, script_editor_apply_action_params, script_create |
| unnamed_script_editor_0x4de0b0 | `script_editor_load_selected_script()` | 36 | cpp_script_editor_load_selected_script | script_editor_script_name_cb, script_editor_load_listbox_cb, script_editor_load_ok_cb |
| unnamed_script_editor_0x4de0b0 | `script_editor_delete_action_cb(int, int)` | 30 | cpp_script_editor_delete_action_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_action_window_cb(int, int)` | 30 | cpp_script_editor_action_window_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_load_listbox_cb(int, int)` | 30 | cpp_script_editor_load_listbox_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_default_action_navpoint()` | 29 | cpp_script_editor_default_action_navpoint | script_create |
| unnamed_script_editor_0x4de0b0 | `script_editor_cutscene_button_cb(int, int)` | 27 | cpp_script_editor_cutscene_button_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_save_ok_cb(int, int)` | 22 | cpp_script_editor_save_ok_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_save_button_cb(int, int)` | 18 | cpp_script_editor_save_button_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_on_load(int, int)` | 18 | cpp_script_editor_on_load | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_new_listbox_cb(int, int)` | 18 | cpp_script_editor_new_listbox_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_new_ok_cb(int, int)` | 17 | cpp_script_editor_new_ok_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_load_ok_cb(int, int)` | 17 | cpp_script_editor_load_ok_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_new_cancel_cb(int, int)` | 16 | cpp_script_editor_new_cancel_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_save_cancel_cb(int, int)` | 14 | cpp_script_editor_save_cancel_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_load_cancel_cb(int, int)` | 14 | cpp_script_editor_load_cancel_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_params_cancel_cb(int, int)` | 13 | cpp_script_editor_params_cancel_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_change_cb(int, int)` | 12 | cpp_script_editor_change_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_load_kind_radio_cb(int, int)` | 11 | cpp_script_editor_load_kind_radio_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_sync_cutscene_button()` | 10 | cpp_script_editor_sync_cutscene_button | script_editor_create_ui, script_editor_cutscene_button_cb, script_editor_load_selected_script |
| unnamed_script_editor_0x4de0b0 | `qsort_cmp_strptr(void const*, void const*)` | 3 | cpp_qsort_cmp_strptr | script_write_level_script |
| unnamed_script_editor_0x4de0b0 | `cmd_remove_nav()` | 1 | cpp_cmd_remove_nav | _GLOBAL__sub_I_unnamed_script_editor_0x4de0b0.cpp |

## editor_windows: 42 functions, 5683 instructions

`script_editor_create_ui` (2,504 instructions: every window, gadget and callback of the editor; it stores the other lanes' callbacks:
take them from editor_shared.rs) and the windows it builds that no other lane owns: ambient sound, door, door lock, creature, level item, choice
(mode list); their callbacks; the `show_*` functions that fill them (called by editor_world's input); the action lists
(`script_editor_fill_action_list(s)`, called by editor_files and editor_world). `list_ambient_sounds` and `list_door_sounds` read folders
(`file_find_files`) but fill this lane's windows: they are here. K220 (`%.1f` of a sound byte through varargs) is in `list_door_sounds`.

| Unit | Function | Instructions | Window | Called from |
|---|---|---|---|---|
| unnamed_script_editor_0x4de0b0 | `script_editor_create_ui()` | 2504 | cpp_script_editor_create_ui | script_editor_frame |
| unnamed_script_editor_0x4de0b0 | `script_editor_fill_action_lists()` | 406 | cpp_script_editor_fill_action_lists | script_editor_update_buttons, script_editor_change_cb |
| unnamed_script_editor_0x4de0b0 | `script_editor_list_door_sounds(lobj*)` | 257 | cpp_script_editor_list_door_sounds | script_editor_handle_input |
| unnamed_script_editor_0x4de0b0 | `script_editor_level_item_ok(int, int)` | 214 | cpp_script_editor_level_item_ok | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_list_ambient_sounds(navpoint*)` | 182 | cpp_script_editor_list_ambient_sounds | script_editor_handle_input |
| unnamed_script_editor_0x4de0b0 | `script_editor_creature_ok(int, int)` | 178 | cpp_script_editor_creature_ok | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_fill_action_list()` | 159 | cpp_script_editor_fill_action_list | script_editor_cutscene_button_cb, script_editor_delete_action_cb, script_editor_show_selection_panel, script_create |
| unnamed_script_editor_0x4de0b0 | `script_editor_door_ok(int, int)` | 149 | cpp_script_editor_door_ok | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_door_sound_inputbox_cb(int, int)` | 111 | cpp_script_editor_door_sound_inputbox_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_show_door_lock(lobj*)` | 102 | cpp_script_editor_show_door_lock | script_editor_handle_input |
| unnamed_script_editor_0x4de0b0 | `script_editor_door_field_cb(int, int)` | 100 | cpp_script_editor_door_field_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_door_key_cb(int, int)` | 91 | cpp_script_editor_door_key_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_level_item_cb(int, int)` | 91 | cpp_script_editor_level_item_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_ambient_name_cb(int, int)` | 89 | cpp_script_editor_ambient_name_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_door_item_cb(int, int)` | 85 | cpp_script_editor_door_item_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_door_lock_ok_cb(int, int)` | 79 | cpp_script_editor_door_lock_ok_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_ambient_field_cb(int, int)` | 77 | cpp_script_editor_ambient_field_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_ambient_ok(int, int)` | 74 | cpp_script_editor_ambient_ok | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_door_sound_radio_cb(int, int)` | 74 | cpp_script_editor_door_sound_radio_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_choice_ok_cb(int, int)` | 68 | cpp_script_editor_choice_ok_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_choice_listbox_cb(int, int)` | 68 | cpp_script_editor_choice_listbox_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_show_creature_info(Character*)` | 53 | cpp_script_editor_show_creature_info | script_editor_handle_input |
| unnamed_script_editor_0x4de0b0 | `script_editor_door_skill_cb(int, int)` | 44 | cpp_script_editor_door_skill_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_level_item_count_cb(int, int)` | 42 | cpp_script_editor_level_item_count_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_show_level_item(navpoint*)` | 40 | cpp_script_editor_show_level_item | script_editor_handle_input |
| unnamed_script_editor_0x4de0b0 | `script_editor_door_lock_value_cb(int, int)` | 38 | cpp_script_editor_door_lock_value_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_creature_level_cb(int, int)` | 38 | cpp_script_editor_creature_level_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_door_lock_give_checkbox_cb(int, int)` | 31 | cpp_script_editor_door_lock_give_checkbox_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_door_locked_cb(int, int)` | 25 | cpp_script_editor_door_locked_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_mode_button_cb(int, int)` | 23 | cpp_script_editor_mode_button_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_door_sound_listbox_cb(int, int)` | 23 | cpp_script_editor_door_sound_listbox_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_decimal_filter_cb(char const*, char)` | 19 | cpp_script_editor_decimal_filter_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_door_key_listbox_cb(int, int)` | 16 | cpp_script_editor_door_key_listbox_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_door_lock_item_listbox_cb(int, int)` | 16 | cpp_script_editor_door_lock_item_listbox_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_door_lock_remove_cb(int, int)` | 16 | cpp_script_editor_door_lock_remove_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_level_item_listbox_cb(int, int)` | 16 | cpp_script_editor_level_item_listbox_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_ambient_listbox_cb(int, int)` | 15 | cpp_script_editor_ambient_listbox_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_ambient_cancel_cb(int, int)` | 14 | cpp_script_editor_ambient_cancel_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_choice_cancel_cb(int, int)` | 14 | cpp_script_editor_choice_cancel_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_door_cancel_cb(int, int)` | 14 | cpp_script_editor_door_cancel_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_creature_cancel_cb(int, int)` | 14 | cpp_script_editor_creature_cancel_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_level_item_cancel_cb(int, int)` | 14 | cpp_script_editor_level_item_cancel_cb | script_editor_create_ui |

## editor_world: 43 functions, 4678 instructions

The frame (`script_editor_frame`, called by main_loop's Rust; `script_editor_no_window_open` by input_os's), the input, picking and the
ray tests, drawing the navpoints and markers, placing (creatures, navpoints, camera navpoints), deleting, selecting (prev / next / first /
focus), the buttons' state, the selection panel, the status line, `navpoint_set_name`, `cmd_render_s3d_navpoints`. The helpers only the editor
uses: `gr_draw_sphere`, `gr_draw_arrow_3d` (gr_line unit; its other functions are vfx_lines'), `ix_ray_sphere`, `ix_ray_box_oriented`,
`ix_ray_boundingbox`, `ui_get_top_modal_window`, `ui_window::is_shown`, `ui_window::find_gadget_by_id`, `ui_button::is_latched / set_latched /
toggle_latched`, `sound_emitter_get_sound / get_repeat_delay`, `cutscene_script_rewind_actors` (each unit's other functions belong to earlier modules:
touch only your windows). Clicked positions vary between runs (editor-trial.md): compare with scenarios that place nothing by mouse.

| Unit | Function | Instructions | Window | Called from |
|---|---|---|---|---|
| unnamed_cutscene_script_0x4ed050 | `cutscene_script_rewind_actors()` | 92 | cpp_cutscene_script_rewind_actors | script_editor_on_time_back |
| unnamed_script_editor_0x4de0b0 | `script_editor_handle_input()` | 628 | cpp_script_editor_handle_input | script_editor_frame |
| unnamed_script_editor_0x4de0b0 | `script_editor_draw_navpoints()` | 429 | cpp_script_editor_draw_navpoints | script_editor_frame |
| unnamed_script_editor_0x4de0b0 | `script_editor_on_delete(int, int)` | 364 | cpp_script_editor_on_delete | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_frame()` | 268 | cpp_script_editor_frame | rs_main_loop_cb_script_editor_frame |
| unnamed_script_editor_0x4de0b0 | `script_editor_add_navpoint(int)` | 251 | cpp_script_editor_add_navpoint | script_editor_handle_input |
| unnamed_script_editor_0x4de0b0 | `script_editor_pick_hover()` | 217 | cpp_script_editor_pick_hover | script_editor_frame |
| unnamed_script_editor_0x4de0b0 | `script_editor_draw_marker(vector3*, float, matrix*, float, gr::Mode)` | 177 | cpp_script_editor_draw_marker | script_editor_draw_navpoints |
| unnamed_script_editor_0x4de0b0 | `script_editor_update_buttons()` | 159 | cpp_script_editor_update_buttons | script_editor_frame |
| unnamed_script_editor_0x4de0b0 | `script_editor_place_creature()` | 145 | cpp_script_editor_place_creature | script_editor_handle_input |
| unnamed_script_editor_0x4de0b0 | `script_editor_navpoint_in_use()` | 106 | cpp_script_editor_navpoint_in_use | script_editor_on_delete |
| unnamed_script_editor_0x4de0b0 | `script_replace_navpoint_references(navpoint*, navpoint*)` | 92 | cpp_script_replace_navpoint_references | script_editor_on_delete |
| unnamed_script_editor_0x4de0b0 | `script_editor_select_prev()` | 87 | cpp_script_editor_select_prev | script_editor_on_prev_next |
| unnamed_script_editor_0x4de0b0 | `script_editor_ray_hit_object(vector3*, matrix*, vector3*, float)` | 85 | cpp_script_editor_ray_hit_object | script_editor_pick_hover, script_editor_add_navpoint |
| unnamed_script_editor_0x4de0b0 | `script_editor_on_new(int, int)` | 77 | cpp_script_editor_on_new | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_show_selection_panel()` | 73 | cpp_script_editor_show_selection_panel | script_editor_handle_input, script_editor_on_prev_next, script_editor_cutscene_button_cb, script_editor_apply_action_params |
| unnamed_script_editor_0x4de0b0 | `script_editor_select_next()` | 65 | cpp_script_editor_select_next | script_editor_on_prev_next |
| unnamed_script_editor_0x4de0b0 | `script_editor_focus_selection()` | 57 | cpp_script_editor_focus_selection | script_editor_select_prev, script_editor_select_next, script_editor_select_first, script_editor_apply_action_params |
| unnamed_script_editor_0x4de0b0 | `navpoint_set_name()` | 53 | cpp_navpoint_set_name | script_editor_create_ui, script_editor_update_buttons, script_editor_handle_input, script_editor_name_inputbox_cb, ... |
| unnamed_script_editor_0x4de0b0 | `cmd_render_s3d_navpoints()` | 53 | cpp_cmd_render_s3d_navpoints | _GLOBAL__sub_I_unnamed_script_editor_0x4de0b0.cpp |
| unnamed_script_editor_0x4de0b0 | `script_editor_select_first()` | 44 | cpp_script_editor_select_first | script_editor_select_prev, script_editor_select_next |
| unnamed_script_editor_0x4de0b0 | `script_editor_add_camera_navpoint()` | 43 | cpp_script_editor_add_camera_navpoint | script_editor_on_new |
| unnamed_script_editor_0x4de0b0 | `script_editor_on_pos_ori(int, int)` | 32 | cpp_script_editor_on_pos_ori | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_clear_selection()` | 31 | cpp_script_editor_clear_selection | script_editor_create_ui, script_editor_update_buttons, script_editor_handle_input |
| unnamed_script_editor_0x4de0b0 | `script_editor_on_prev_next(int, int)` | 29 | cpp_script_editor_on_prev_next | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_no_window_open()` | 26 | cpp_script_editor_no_window_open | input_os_c_script_editor_no_window_open |
| unnamed_script_editor_0x4de0b0 | `script_editor_on_time_back(int, int)` | 26 | cpp_script_editor_on_time_back | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_name_inputbox_cb(int, int)` | 21 | cpp_script_editor_name_inputbox_cb | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_on_pause(int, int)` | 19 | cpp_script_editor_on_pause | script_editor_create_ui |
| unnamed_script_editor_0x4de0b0 | `script_editor_set_status(char const*)` | 8 | cpp_script_editor_set_status | script_editor_handle_input, script_editor_on_delete, navpoint_set_name, script_editor_place_creature, ... |
| unnamed_gr_line_0x53e520 | `gr_draw_sphere(vector3 const*, float, gr::Mode)` | 232 | cpp_gr_draw_sphere | script_editor_draw_navpoints |
| unnamed_gr_line_0x53e520 | `gr_draw_arrow_3d(vector3 const*, matrix const*, vector3 const*, gr::Mode)` | 212 | cpp_gr_draw_arrow_3d | script_editor_frame |
| unnamed_ix_0x53ac20 | `ix_ray_boundingbox(vector3 const*, vector3 const*, vector3 const*, vector3 const*, vector3*)` | 181 | cpp_ix_ray_boundingbox | ix_ray_box_oriented |
| unnamed_ix_0x53ac20 | `ix_ray_sphere(vector3*, float*, ix_ray*, float, vector3 const*, float)` | 96 | cpp_ix_ray_sphere | script_editor_ray_hit_object |
| unnamed_ix_0x53ac20 | `ix_ray_box_oriented(ix_ray*, vector3 const*, matrix const*, vector3 const*, vector3*)` | 92 | cpp_ix_ray_box_oriented | script_editor_ray_hit_object |
| unnamed_sound_emitter_0x546150 | `sound_emitter_get_sound(int)` | 8 | cpp_sound_emitter_get_sound | script_editor_draw_navpoints, script_editor_list_ambient_sounds, script_write_level_table |
| unnamed_sound_emitter_0x546150 | `sound_emitter_get_repeat_delay(int)` | 8 | cpp_sound_emitter_get_repeat_delay | script_editor_list_ambient_sounds, script_write_level_table |
| unnamed_ui_button_0x526940 | `ui_button::set_latched(bool)` | 7 | ui_button_eo_cpp::cpp_set_latched | script_editor_update_buttons, script_editor_handle_input, script_editor_on_pos_ori, script_editor_new_cancel_cb, ... |
| unnamed_ui_button_0x526940 | `ui_button::is_latched()` | 7 | ui_button_eo_cpp::cpp_is_latched | script_editor_frame, script_editor_update_buttons, script_editor_handle_input, script_editor_on_new, ... |
| unnamed_ui_button_0x526940 | `ui_button::toggle_latched()` | 2 | ui_button_eo_cpp::cpp_toggle_latched | script_editor_on_pos_ori, script_editor_on_new, script_editor_cutscene_button_cb |
| unnamed_ui_manager_0x52f570 | `ui_get_top_modal_window()` | 29 | cpp_ui_get_top_modal_window | script_editor_handle_input |
| window | `ui_window::is_shown()` | 32 | ui_window_eo_cpp::cpp_is_shown | ui_get_top_modal_window |
| window | `ui_window::find_gadget_by_id(int)` | 15 | ui_window_eo_cpp::cpp_find_gadget_by_id | editor_dialog_handle_event, script_editor_on_pos_ori, script_editor_ambient_field_cb, script_editor_door_field_cb, ... |
