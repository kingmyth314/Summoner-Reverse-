// The public names of the inventory difftest (src/rust/pathfinding/src/inventory/difftest.cpp): each calls the C++
// reference body. Generated from the function list (round 8); not original code.
void inv_cameras_parse_table() { cpp_inv_cameras_parse_table(); }
void inventory_load_bitmaps() { cpp_inventory_load_bitmaps(); }
void inventory_init(bool open_mode) { cpp_inventory_init(open_mode); }
void inventory_page_in_equipped() { cpp_inventory_page_in_equipped(); }
void inventory_update_species_tab() { cpp_inventory_update_species_tab(); }
void inventory_update_category_buttons() { cpp_inventory_update_category_buttons(); }
int inventory_category_first_index(int category) { return cpp_inventory_category_first_index(category); }
void inventory_update_scrollbar() { cpp_inventory_update_scrollbar(); }
void inventory_update_trade_buttons() { cpp_inventory_update_trade_buttons(); }
void inventory_update_equip_slots() { cpp_inventory_update_equip_slots(); }
void inventory_count_rows() { cpp_inventory_count_rows(); }
void inventory_leave() { cpp_inventory_leave(); }
bool inventory_mouse_in_panel(int x, int y) { return cpp_inventory_mouse_in_panel(x, y); }
int inventory_frame(int key) { return cpp_inventory_frame(key); }
int inventory_handle_click(int key) { return cpp_inventory_handle_click(key); }
party_inventory_entry *inventory_get_list_item(int row) { return cpp_inventory_get_list_item(row); }
int inventory_equip_index_for_button(int button) { return cpp_inventory_equip_index_for_button(button); }
void inventory_update_item_buttons(item_info *item, bool from_list) { cpp_inventory_update_item_buttons(item, from_list); }
bool inventory_can_identify() { return cpp_inventory_can_identify(); }
void inventory_hover_tooltips(int button) { cpp_inventory_hover_tooltips(button); }
void inventory_show_item_info() { cpp_inventory_show_item_info(); }
void inventory_page_up() { cpp_inventory_page_up(); }
void inventory_page_down() { cpp_inventory_page_down(); }
void inventory_button_action(int id) { cpp_inventory_button_action(id); }
void inventory_goto_other_screen() { cpp_inventory_goto_other_screen(); }
void inventory_goto_status() { cpp_inventory_goto_status(); }
void inventory_prev_member() { cpp_inventory_prev_member(); }
void inventory_next_member() { cpp_inventory_next_member(); }
void inventory_scroll_up() { cpp_inventory_scroll_up(); }
void inventory_scroll_down() { cpp_inventory_scroll_down(); }
void inventory_goto_category0() { cpp_inventory_goto_category0(); }
void inventory_goto_category1() { cpp_inventory_goto_category1(); }
void inventory_goto_category2() { cpp_inventory_goto_category2(); }
void inventory_goto_category3() { cpp_inventory_goto_category3(); }
void inventory_goto_category4() { cpp_inventory_goto_category4(); }
void interface_close_screen() { cpp_interface_close_screen(); }
void inventory_update_buttons() { cpp_inventory_update_buttons(); }
void inventory_drag_scrollbar() { cpp_inventory_drag_scrollbar(); }
int inventory_popup_result(int key) { return cpp_inventory_popup_result(key); }
void inventory_use_selected_item() { cpp_inventory_use_selected_item(); }
void inventory_use_list_item_begin(party_inventory_entry *entry) { cpp_inventory_use_list_item_begin(entry); }
void inventory_use_equipped_item_begin(int slot) { cpp_inventory_use_equipped_item_begin(slot); }
void inventory_identify_item() { cpp_inventory_identify_item(); }
void inventory_confirm_destroy() { cpp_inventory_confirm_destroy(); }
void inventory_confirm_destroy_cb(int button) { cpp_inventory_confirm_destroy_cb(button); }
void inventory_destroy_selected_item() { cpp_inventory_destroy_selected_item(); }
void inventory_drag_to_equip() { cpp_inventory_drag_to_equip(); }
void inventory_equip_item(int slot, party_inventory_entry *entry) { cpp_inventory_equip_item(slot, entry); }
void inventory_drag_from_equip() { cpp_inventory_drag_from_equip(); }
void inventory_unequip_item(int slot) { cpp_inventory_unequip_item(slot); }
void inventory_swap_rings() { cpp_inventory_swap_rings(); }
void inventory_draw() { cpp_inventory_draw(); }
void inventory_draw_list_rows() { cpp_inventory_draw_list_rows(); }
void inventory_set_row_color(int row) { cpp_inventory_set_row_color(row); }
void inventory_draw_scrollbar() { cpp_inventory_draw_scrollbar(); }
void inventory_draw_item_model() { cpp_inventory_draw_item_model(); }
void ui_render_item_mesh(void *mesh, vector3 *pos, matrix3 *orient) { cpp_ui_render_item_mesh(mesh, pos, orient); }
void inventory_item_view_offset(ItemType *type) { cpp_inventory_item_view_offset(type); }
void inventory_model_view_begin(int slot) { cpp_inventory_model_view_begin(slot); }
void inventory_model_view_end() { cpp_inventory_model_view_end(); }
void inventory_draw_character() { cpp_inventory_draw_character(); }
void inventory_render_character(Character *c, vector3 *pos, matrix3 *orient) { cpp_inventory_render_character(c, pos, orient); }
void inventory_draw_drag_item() { cpp_inventory_draw_drag_item(); }
void inventory_draw_item_preview(item_info *item) { cpp_inventory_draw_item_preview(item); }
void inventory_preview_view_begin(int item_slot) { cpp_inventory_preview_view_begin(item_slot); }
void inventory_draw_equipped_hover() { cpp_inventory_draw_equipped_hover(); }
void inventory_refresh_for_character() { cpp_inventory_refresh_for_character(); }
void world_use_item_on_object(party_inventory_entry *entry, Character *obj) { cpp_world_use_item_on_object(entry, obj); }
void world_use_equipped_item_on_object(int slot, Character *obj) { cpp_world_use_equipped_item_on_object(slot, obj); }
void world_use_item_at_point(party_inventory_entry *entry, void *point, int arg) { cpp_world_use_item_at_point(entry, point, arg); }
void item_info_popup_load_bitmaps() { cpp_item_info_popup_load_bitmaps(); }
void item_info_popup_open_item(item_info *item) { cpp_item_info_popup_open_item(item); }
void item_info_popup_setup() { cpp_item_info_popup_setup(); }
void item_info_popup_update_scrollbar() { cpp_item_info_popup_update_scrollbar(); }
void item_info_popup_open_type(int type) { cpp_item_info_popup_open_type(type); }
int item_info_popup_frame(int key) { return cpp_item_info_popup_frame(key); }
int item_info_popup_handle_click(int key) { return cpp_item_info_popup_handle_click(key); }
void item_info_popup_page_up() { cpp_item_info_popup_page_up(); }
void item_info_popup_page_down() { cpp_item_info_popup_page_down(); }
void item_info_popup_close() { cpp_item_info_popup_close(); }
void item_info_popup_button_action(int id) { cpp_item_info_popup_button_action(id); }
void item_info_popup_scroll_up() { cpp_item_info_popup_scroll_up(); }
void item_info_popup_scroll_down() { cpp_item_info_popup_scroll_down(); }
void item_info_popup_update_buttons() { cpp_item_info_popup_update_buttons(); }
void item_info_popup_drag_scrollbar() { cpp_item_info_popup_drag_scrollbar(); }
void item_info_popup_render() { cpp_item_info_popup_render(); }
void item_info_popup_draw_title() { cpp_item_info_popup_draw_title(); }
void item_info_popup_draw_text() { cpp_item_info_popup_draw_text(); }
void item_info_popup_draw_scrollbar() { cpp_item_info_popup_draw_scrollbar(); }
void item_info_popup_draw_model() { cpp_item_info_popup_draw_model(); }
void item_info_popup_view_begin() { cpp_item_info_popup_view_begin(); }
void item_info_popup_view_end() { cpp_item_info_popup_view_end(); }
bool item_info_popup_is_active() { return cpp_item_info_popup_is_active(); }
