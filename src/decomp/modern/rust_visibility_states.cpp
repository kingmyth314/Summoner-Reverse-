// The Rust port, round 5 (docs/future/rust-port.md, src/rust/notes/visibility_states.md, 2026-12-15): the glue of the
// module visibility_states (game/pathfinding_visibility.cpp and game/unnamed_states_0x431870.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_VISIBILITY_STATES. Not original code.
//
// --rust (RUST_VISIBILITY_STATES): each of the 25 ported public names forwards to the Rust export
// rs_visibility_states_<name> (src/rust/pathfinding/src/visibility_states.rs); the C++ bodies, renamed cpp_<name> in
// the units (engine/rust/visibility_states_rust.h), are linked but not called. The Rust's call counters are logged
// every 5 s and at exit ([Debug] ExperimentalLog=1), with three event counters (a 51st point on one sweep ray, a
// 1025th, a BSP node of an unknown type).
//
// --rust-check (RUST_VISIBILITY_STATES_CHECK as well):
//   - the 11 visibility functions and state_boot_leave run both sides, the Rust first, and compare. The snapshot is
//     the visibility unit's .bss without its four read_tsc totals (pathvis_edge_lists, the edge pool and its free
//     list, the ray flag, the pending edge, the tag, origin, target, the alt-mode flag, the pool's init flag) and,
//     for sort_points_clockwise and determine_point_visibility, the nodes of the current graph
//     (pf_graphs[pf_cur_size][pf_cur_layer], the only one they write). Not compared: the four read_tsc totals and
//     determine_point_visibility's timing report in string_buffer (clock readings), written by both sides, the
//     C++'s last. The calls out (read_tsc, timer_get, the pure seg2d tests of the pathfinding geometry unit) are
//     harmless twice (rust-port.md, "Second module"). Only the outermost entry compares (the depth guard); the C++
//     bodies' calls of the unit's public names come back here nested and run the C++ alone.
//   - the 13 other state functions are trace-only (the C++ alone): they change the game sequence's state
//     (gameseq_set_state runs the leave and enter functions of the states), the interface screen, the music, the
//     objects, the party inventory, the items, the level names, the console's argument parser, the load-game screen's
//     gadgets and the file system's find list, none of which a snapshot can take back. Their test is the
//     frame-by-frame trace of --rust against plain (docs/future/repeatable-runs.md) and the difftest
//     (tools/rust-visibility_states-difftest.mjs).
#ifdef RUST_VISIBILITY_STATES
#ifndef RUST_VISIBILITY_STATES_RETIRED   // round 15: the whole file, stage 2 (2026-12-23): retired, the callbacks are src/rust/pathfinding/src/rewire/visibility_states.rs, the public names tools/retire-aliases/visibility_states.txt

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "vsdk/os/debug.h"
#include "vsdk/os/console.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timer.h"
#include "vsdk/vfile/file.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/ui/ui.h"
#include "vsdk/ui/ui_gadgets.h"
#include "vsdk/ui/window.h"
#include "vsdk/math/vector.h"
#include "engine/objects/objects.h"
#include "engine/gamesound/gamesound.h"
#include "engine/ai/pathfinding.h"
#include "engine/ai/pathfinding_visibility.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/conversation.h"
#include "levelscripts/savegame.h"
#include "summoner/summoner.h"
#include "summoner/level_info.h"
#include "summoner/interface/interface.h"
#include "engine/rust/visibility_states_rust.h"
// The snapshot holds the current graph's nodes (0x40 bytes each).
#define RG_SNAP_BYTES (1 << 20)
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_SORT_POINTS_CLOCKWISE, F_MAKE_INITIAL_EDGE_TREE, F_ADD_EDGE_NODE, F_EDGE_POOL_INIT, F_INSERT_SORTED,
    F_ADD_OR_REMOVE_EDGE, F_FREE_EDGE_NODE, F_INSERT_BY_SIDE, F_DO_SINGLE_VIS_CHECK, F_DETERMINE_POINT_VISIBILITY,
    F_BSP_CONTAINS, F_GAME_CHANGE_LEVEL, F_CMD_US_OPEN_DEMO, F_STATE_BOOT_ENTER, F_BUILD_STAMP_SHOW, F_STATE_BOOT_LEAVE,
    F_STATE_BOOT_FRAME, F_STATE_TITLE_ENTER, F_STATE_TITLE_FRAME, F_STATE_LOADGAME_ENTER, F_LOADGAME_LEVEL_LIST_CB,
    F_LOADGAME_LIST_DBLCLICK_CB, F_LOADGAME_LOAD_CB, F_STATE_LOADGAME_FRAME, F_STATE_LOADGAME_LEAVE, F_COUNT
};
static_assert(F_COUNT == RS_VS_FN_COUNT, "rust_visibility_states: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "sort_points_clockwise", "make_initial_edge_tree", "pathvis_add_edge_node", "pathvis_edge_pool_init",
    "pathvis_insert_sorted", "add_or_remove_edge", "pathvis_free_edge_node", "pathvis_insert_by_side",
    "do_single_vis_check", "determine_point_visibility", "pathvis_bsp_contains", "game_change_level",
    "cmd_us_open_demo", "state_boot_enter", "build_stamp_show", "state_boot_leave", "state_boot_frame",
    "state_title_enter", "state_title_frame", "state_loadgame_enter", "loadgame_level_list_cb",
    "loadgame_list_dblclick_cb", "loadgame_load_cb", "state_loadgame_frame", "state_loadgame_leave",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0,
};

// ---- The shims (the Rust's calls out of the module) -----------------------------------------------------------------
struct rs_vs_globals {
    char *prev_filename, *filename, *script_name;
    int *entry_point;
    bool *entered_by_load;
    char *string_buf;
};
extern "C" {
#ifndef RUST_VISIBILITY_STATES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_visibility_states_cb_read_tsc() { return read_tsc(); }
int rs_visibility_states_cb_timer_get(int scale) { return timer_get(scale); }
int rs_visibility_states_cb_seg2d_segment_intersect(const seg2d *a, const seg2d *b, vector2 *out)
{
    return seg2d_segment_intersect(a, b, out);
}
bool rs_visibility_states_cb_seg2d_point_left_of(const vector2 *p, const seg2d *s, int flags)
{
    return seg2d_point_left_of(p, s, flags);
}
void rs_visibility_states_cb_debug_error(const char *file, int line, const char *msg) { DebugError(file, line, msg); }
#endif
void rs_visibility_states_cb_sprintf_i(const char *fmt, int v) { sprintf(string_buffer, fmt, v); }
void rs_visibility_states_cb_sprintf_d(const char *fmt, double v) { sprintf(string_buffer, fmt, v); }
void rs_visibility_states_cb_sprintf_ss(const char *fmt, const char *a, const char *b) { sprintf(string_buffer, fmt, a, b); }

const rs_vs_globals *rs_visibility_states_cb_globals()
{
    static rs_vs_globals g;
    g.prev_filename = level_prev_filename;
    g.filename = level_filename;
    g.script_name = level_script_name;
    g.entry_point = &level_entry_point;
    g.entered_by_load = &level_entered_by_load;
    g.string_buf = string_buffer;
    return &g;
}
#ifndef RUST_VISIBILITY_STATES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_visibility_states_cb_level_script_find(const char *name) { return level_script_find(name); }
#endif
const char *rs_visibility_states_cb_level_script_table_name(int i) { return level_script_table[i].name; }
#ifndef RUST_VISIBILITY_STATES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_visibility_states_cb_pending_load_length() { return savegame_state.pending_load_length(); }
void rs_visibility_states_cb_gameseq_set_state(int state) { gameseq_set_state(state); }
int rs_visibility_states_cb_gameseq_get_state() { return gameseq_get_state(); }
int rs_visibility_states_cb_gameseq_get_prev_state() { return gameseq_get_prev_state(); }
void rs_visibility_states_cb_process_command(int arg_types) { process_command(arg_types); }
void rs_visibility_states_cb_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
void rs_visibility_states_cb_cursor_set_type(int bm) { cursor_set_type(bm); }
void rs_visibility_states_cb_input_flush() { input_flush(); }
void rs_visibility_states_cb_interface_set_screen(int id, void *arg) { interface_set_screen(id, arg); }
int rs_visibility_states_cb_interface_frame(int key) { return interface_frame(key); }
void rs_visibility_states_cb_interface_draw() { interface_draw(); }
int rs_visibility_states_cb_poll_input_events() { return PollInputEvents(); }
int rs_visibility_states_cb_build_stamp_check() { return build_stamp_check(); }
void rs_visibility_states_cb_build_stamp_get_name(char *out, int size) { build_stamp_get_name(out, size); }
void rs_visibility_states_cb_gr_clear() { gr_clear(); }
void rs_visibility_states_cb_gr_set_color(int r, int g, int b, int a) { gr_set_color(r, g, b, a); }
#endif
void rs_visibility_states_cb_gr_string(int x, int y, const char *s, int font) { gr_string(x, y, s, font, gr_string_mode); }
#ifndef RUST_VISIBILITY_STATES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_visibility_states_cb_gr_flip() { gr_flip(); }
int rs_visibility_states_cb_key_inkey() { return key_inkey(); }
#endif
void rs_visibility_states_cb_exit(int code) { exit(code); }
#ifndef RUST_VISIBILITY_STATES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_visibility_states_cb_music_find_by_name(const char *name) { return music_find_by_name(name); }
void rs_visibility_states_cb_music_play(int index, bool loop) { music_play(index, loop); }
void rs_visibility_states_cb_objects_reset() { objects_reset(); }
void rs_visibility_states_cb_party_inventory_reset() { party_inventory_reset(); }
void rs_visibility_states_cb_items_reset_for_new_game() { items_reset_for_new_game(); }
#endif
void rs_visibility_states_cb_gr_set_vsync(bool on) { gr_set_vsync(on); }
#ifndef RUST_VISIBILITY_STATES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_visibility_states_cb_gr_screen_width() { return gr_screen_width(); }
int rs_visibility_states_cb_gr_screen_height() { return gr_screen_height(); }
int rs_visibility_states_cb_ui_process(int key, bool clear_clicks) { return ui_process(key, clear_clicks); }
void rs_visibility_states_cb_ui_draw() { ui_draw(NULL); }
#endif

// The load-game screen (state 8): its objects by number (the Rust's O_* order) and the members it uses.
void *rs_visibility_states_cb_object(int which)
{
    switch (which) {
    case 0: return &loadgame_window;
    case 1: return &loadgame_level_listbox;
    case 2: return &loadgame_save_listbox;
    case 3: return &loadgame_title_static;
    case 4: return &loadgame_load_button;
    case 5: return &loadgame_cancel_button;
    }
    return NULL;
}
#ifndef RUST_VISIBILITY_STATES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_visibility_states_cb_window_init(void *w, int x, int y, int wd, int h, int id, int flags)
{
    ((ui_window *)w)->init(x, y, wd, h, id, flags);
}
#endif
// The C++ calls the destroy slot on the object itself (a direct call).
#ifndef RUST_VISIBILITY_STATES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_visibility_states_cb_window_dtor(void *w) { ((ui_window *)w)->ui_window::dtor(); }
void rs_visibility_states_cb_button_create(void *b, void *win, int x, int y, int w, int h, int id, int flags, bool owned)
{
    ((ui_button *)b)->create((ui_window *)win, x, y, w, h, id, flags, owned);
}
void rs_visibility_states_cb_button_set_text(void *b, const char *text) { ((ui_button *)b)->set_text(text); }
#endif
void rs_visibility_states_cb_button_set_font(void *b, int font) { ((ui_button *)b)->font = font; }
#ifndef RUST_VISIBILITY_STATES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_visibility_states_cb_button_press(void *b) { ((ui_button *)b)->press(); }
#endif
// The Rust's CB_* order: the callbacks are the public names (this file defines them).
void rs_visibility_states_cb_set_callback(void *g, int which)
{
    bool (*cb)(int, int) = which == 0 ? loadgame_load_cb : which == 1 ? loadgame_level_list_cb : loadgame_list_dblclick_cb;
    ui_element *e = (g == &loadgame_load_button || g == &loadgame_cancel_button) ? (ui_element *)(ui_button *)g
                                                                                 : (ui_element *)(ui_listbox *)g;
    e->callback = cb;
}
#ifndef RUST_VISIBILITY_STATES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_visibility_states_cb_listbox_create(void *l, void *win, int x, int y, int w, int h, int cw, int ch, int id,
                                            int flags, bool owned)
{
    ((ui_listbox *)l)->create((ui_window *)win, x, y, w, h, cw, ch, id, flags, owned);
}
#endif
void rs_visibility_states_cb_listbox_set_margins(void *l, int margin, int v_margin)
{
    ((ui_listbox *)l)->margin = margin;
    ((ui_listbox *)l)->v_margin = v_margin;
}
#ifndef RUST_VISIBILITY_STATES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_visibility_states_cb_set_focus(void *l) { ((ui_listbox *)l)->set_focus(); }
void *rs_visibility_states_cb_listbox_add_entry(void *l, const char *text, int font, int indent, int wrap_indent,
                                                int spacing)
{
    return ((ui_listbox *)l)->add_entry(text, font, indent, wrap_indent, spacing);
}
void rs_visibility_states_cb_listbox_select_entry(void *l, void *e, bool scroll)
{
    ((ui_listbox *)l)->select_entry((ui_listbox_entry *)e, scroll);
}
bool rs_visibility_states_cb_listbox_select_by_text(void *l, const char *text, bool scroll)
{
    return ((ui_listbox *)l)->select_by_text(text, scroll);
}
void *rs_visibility_states_cb_listbox_find_by_text(void *l, const char *text) { return ((ui_listbox *)l)->find_by_text(text); }
void *rs_visibility_states_cb_listbox_get_selected(void *l) { return ((ui_listbox *)l)->get_selected(); }
void rs_visibility_states_cb_listbox_clear(void *l) { ((ui_listbox *)l)->clear(); }
#endif
// As the C++: no NULL check (loadgame_level_list_cb's refill reads a NULL entry's text, a bug of the original).
const char *rs_visibility_states_cb_entry_text(void *e) { return ((ui_listbox_entry *)e)->text; }
#ifndef RUST_VISIBILITY_STATES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_visibility_states_cb_static_create(void *s, void *win, int x, int y, int w, int h, int id, bool owned)
{
    ((ui_static *)s)->create((ui_window *)win, x, y, w, h, id, owned);
}
void rs_visibility_states_cb_file_find_files(file_find_list *list, int path_id, const char *pattern, int flags, void *cb)
{
    file_find_files(list, path_id, pattern, flags, cb);
}
#endif
const char *rs_visibility_states_cb_file_node_name(file_find_list *node) { return ((file_find_node *)node)->name; }
void rs_visibility_states_cb_file_node_delete(file_find_list *node) { delete (file_find_node *)node; }
}
static_assert(offsetof(file_find_list, next) == 0 && offsetof(file_find_list, prev) == sizeof(void *)
              && sizeof(file_find_node) <= 0x50,
              "rust_visibility_states: file_find_list (the Rust's head has 0x50 bytes)");

// ---- The module, the report -------------------------------------------------------------------------------------------
RG_COUNTERS(F_COUNT);
RG_MODULE(M, "visibility_states", F_COUNT, fn_names, rs_visibility_states_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_VISIBILITY_STATES_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

static void report(const char *when)
{
    char extra[256];
    snprintf(extra, sizeof extra, "; events: pending past 50 %llu, past 1024 %llu, BSP node of unknown type %llu",
             rs_visibility_states_counters[RS_VS_EV_PENDING_OVER], rs_visibility_states_counters[RS_VS_EV_PENDING_DROP],
             rs_visibility_states_counters[RS_VS_EV_BSP_TYPE]);
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_visibility_states_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust visibility_states: %s", check ? "check mode (--rust-check): 12 compared, 13 trace-only" : "--rust");
    if (r == 2)
        report("5 s");
}
void rust_visibility_states_level_loaded() {}

#ifndef RUST_VISIBILITY_STATES_CHECK
// ---- --rust: the public names forward to the Rust ----------------------------------------------------------------------
pf_vis_node *sort_points_clockwise(const vector2 *pt) { return rs_visibility_states_sort_points_clockwise(pt); }
void make_initial_edge_tree(const vector2 *pt) { rs_visibility_states_make_initial_edge_tree(pt); }
pathvis_edge *pathvis_add_edge_node() { return rs_visibility_states_pathvis_add_edge_node(); }
void pathvis_edge_pool_init() { rs_visibility_states_pathvis_edge_pool_init(); }
void pathvis_insert_sorted(pathvis_edge *e, int layer) { rs_visibility_states_pathvis_insert_sorted(e, layer); }
void add_or_remove_edge(pf_edge *edge, int layer, vector2 *pos) { rs_visibility_states_add_or_remove_edge(edge, layer, pos); }
void pathvis_free_edge_node(pathvis_edge *e) { rs_visibility_states_pathvis_free_edge_node(e); }
void pathvis_insert_by_side(pathvis_edge *e, int layer) { rs_visibility_states_pathvis_insert_by_side(e, layer); }
int do_single_vis_check(pf_vis_node *from, pf_vis_node *to, bool all)
{
    return rs_visibility_states_do_single_vis_check(from, to, all);
}
void determine_point_visibility(const vector2 *pt, int layer) { rs_visibility_states_determine_point_visibility(pt, layer); }
bool pathvis_bsp_contains(const vector2 *pt, pf_bsp *node) { return rs_visibility_states_pathvis_bsp_contains(pt, node); }

void game_change_level(const char *filename, void *arg) { rs_visibility_states_game_change_level(filename, arg); }
void cmd_us_open_demo() { rs_visibility_states_cmd_us_open_demo(); }
void state_boot_enter() { rs_visibility_states_state_boot_enter(); }
void build_stamp_show() { rs_visibility_states_build_stamp_show(); }
void state_boot_leave() { rs_visibility_states_state_boot_leave(); }
void state_boot_frame() { rs_visibility_states_state_boot_frame(); }
void state_title_enter() { rs_visibility_states_state_title_enter(); }
void state_title_frame() { rs_visibility_states_state_title_frame(); }
void state_loadgame_enter() { rs_visibility_states_state_loadgame_enter(); }
bool loadgame_level_list_cb(int event, int value) { return rs_visibility_states_loadgame_level_list_cb(event, value); }
bool loadgame_list_dblclick_cb(int event, int value) { return rs_visibility_states_loadgame_list_dblclick_cb(event, value); }
bool loadgame_load_cb(int event, int value) { return rs_visibility_states_loadgame_load_cb(event, value); }
void state_loadgame_frame() { rs_visibility_states_state_loadgame_frame(); }
void state_loadgame_leave() { rs_visibility_states_state_loadgame_leave(); }

#else
// ---- --rust-check ---------------------------------------------------------------------------------------------------------
static rg_snapshot snap;

// The visibility unit's .bss the functions write (without the read_tsc totals), and with `nodes` the current graph's
// nodes.
static void snap_vis(bool nodes)
{
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, pathvis_edge_lists);
    RG_SNAP_VAR(&snap, pathvis_edge_pool);
    RG_SNAP_VAR(&snap, pathvis_free_edges);
    RG_SNAP_VAR(&snap, pathvis_ray_clear);
    RG_SNAP_VAR(&snap, pathvis_pending_edge);
    RG_SNAP_VAR(&snap, pathvis_edge_tag);
    RG_SNAP_VAR(&snap, pathvis_origin);
    RG_SNAP_VAR(&snap, pathvis_target);
    RG_SNAP_VAR(&snap, pathvis_alt_mode);
    RG_SNAP_VAR(&snap, pathvis_edge_pool_inited);
    if (nodes && pf_cur_size >= 0 && pf_cur_size < PF_NUM_SIZES && pf_cur_layer >= 0 && pf_cur_layer < PF_MAX_LAYERS) {
        pf_graph *g = &pf_graphs[pf_cur_size][pf_cur_layer];
        if (g->points && g->count > 0)
            rg_snap_add(&snap, "nodes", g->points, (size_t)g->count * sizeof(pf_vis_node));
    }
    rg_snap_save(&snap);
}
static void finish(rg_check *k, const char *what)
{
    rg_snap_compare(&snap, k, true);
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s %s size %d layer %d", k->why, what, pf_cur_size, pf_cur_layer);
}
static void node_text(char *buf, size_t n, const pf_vis_node *p)
{
    if (p && p->pos)
        snprintf(buf, n, "node %p (%08x %08x) layer %d", (const void *)p, rg_fbits(p->pos->x), rg_fbits(p->pos->y), p->layer);
    else
        snprintf(buf, n, "node %p", (const void *)p);
}

pf_vis_node *sort_points_clockwise(const vector2 *pt)
{
    RG_NESTED(&M, F_SORT_POINTS_CLOCKWISE, cpp_sort_points_clockwise(pt));
    rg_check k;
    rg_begin(&k, &M, F_SORT_POINTS_CLOCKWISE);
    snap_vis(true);
    pf_vis_node *r = rs_visibility_states_sort_points_clockwise(pt);
    rg_snap_mid(&snap);
    M.cpp[F_SORT_POINTS_CLOCKWISE]++;
    pf_vis_node *v = cpp_sort_points_clockwise(pt);
    rg_ck_p(&k, "result", r, v);
    char what[96];
    snprintf(what, sizeof what, "pt %08x %08x", rg_fbits(pt->x), rg_fbits(pt->y));
    finish(&k, what);
    return v;
}
void make_initial_edge_tree(const vector2 *pt)
{
    RG_NESTED(&M, F_MAKE_INITIAL_EDGE_TREE, cpp_make_initial_edge_tree(pt));
    rg_check k;
    rg_begin(&k, &M, F_MAKE_INITIAL_EDGE_TREE);
    snap_vis(false);
    rs_visibility_states_make_initial_edge_tree(pt);
    rg_snap_mid(&snap);
    M.cpp[F_MAKE_INITIAL_EDGE_TREE]++;
    cpp_make_initial_edge_tree(pt);
    char what[96];
    snprintf(what, sizeof what, "pt %08x %08x", rg_fbits(pt->x), rg_fbits(pt->y));
    finish(&k, what);
}
pathvis_edge *pathvis_add_edge_node()
{
    RG_NESTED(&M, F_ADD_EDGE_NODE, cpp_pathvis_add_edge_node());
    rg_check k;
    rg_begin(&k, &M, F_ADD_EDGE_NODE);
    snap_vis(false);
    pathvis_edge *r = rs_visibility_states_pathvis_add_edge_node();
    rg_snap_mid(&snap);
    M.cpp[F_ADD_EDGE_NODE]++;
    pathvis_edge *v = cpp_pathvis_add_edge_node();
    rg_ck_p(&k, "result", r, v);
    finish(&k, "");
    return v;
}
void pathvis_edge_pool_init()
{
    RG_NESTED(&M, F_EDGE_POOL_INIT, cpp_pathvis_edge_pool_init());
    rg_check k;
    rg_begin(&k, &M, F_EDGE_POOL_INIT);
    snap_vis(false);
    rs_visibility_states_pathvis_edge_pool_init();
    rg_snap_mid(&snap);
    M.cpp[F_EDGE_POOL_INIT]++;
    cpp_pathvis_edge_pool_init();
    finish(&k, "");
}
void pathvis_insert_sorted(pathvis_edge *e, int layer)
{
    RG_NESTED(&M, F_INSERT_SORTED, cpp_pathvis_insert_sorted(e, layer));
    rg_check k;
    rg_begin(&k, &M, F_INSERT_SORTED);
    snap_vis(false);
    rs_visibility_states_pathvis_insert_sorted(e, layer);
    rg_snap_mid(&snap);
    M.cpp[F_INSERT_SORTED]++;
    cpp_pathvis_insert_sorted(e, layer);
    char what[64];
    snprintf(what, sizeof what, "edge %p layer %d", (void *)e, layer);
    finish(&k, what);
}
void add_or_remove_edge(pf_edge *edge, int layer, vector2 *pos)
{
    RG_NESTED(&M, F_ADD_OR_REMOVE_EDGE, cpp_add_or_remove_edge(edge, layer, pos));
    rg_check k;
    rg_begin(&k, &M, F_ADD_OR_REMOVE_EDGE);
    snap_vis(false);
    rs_visibility_states_add_or_remove_edge(edge, layer, pos);
    rg_snap_mid(&snap);
    M.cpp[F_ADD_OR_REMOVE_EDGE]++;
    cpp_add_or_remove_edge(edge, layer, pos);
    char what[64];
    snprintf(what, sizeof what, "edge %p layer %d", (void *)edge, layer);
    finish(&k, what);
}
void pathvis_free_edge_node(pathvis_edge *e)
{
    RG_NESTED(&M, F_FREE_EDGE_NODE, cpp_pathvis_free_edge_node(e));
    rg_check k;
    rg_begin(&k, &M, F_FREE_EDGE_NODE);
    snap_vis(false);
    rs_visibility_states_pathvis_free_edge_node(e);
    rg_snap_mid(&snap);
    M.cpp[F_FREE_EDGE_NODE]++;
    cpp_pathvis_free_edge_node(e);
    finish(&k, "");
}
void pathvis_insert_by_side(pathvis_edge *e, int layer)
{
    RG_NESTED(&M, F_INSERT_BY_SIDE, cpp_pathvis_insert_by_side(e, layer));
    rg_check k;
    rg_begin(&k, &M, F_INSERT_BY_SIDE);
    snap_vis(false);
    rs_visibility_states_pathvis_insert_by_side(e, layer);
    rg_snap_mid(&snap);
    M.cpp[F_INSERT_BY_SIDE]++;
    cpp_pathvis_insert_by_side(e, layer);
    char what[64];
    snprintf(what, sizeof what, "edge %p layer %d", (void *)e, layer);
    finish(&k, what);
}
int do_single_vis_check(pf_vis_node *from, pf_vis_node *to, bool all)
{
    RG_NESTED(&M, F_DO_SINGLE_VIS_CHECK, cpp_do_single_vis_check(from, to, all));
    rg_check k;
    rg_begin(&k, &M, F_DO_SINGLE_VIS_CHECK);
    snap_vis(false);
    int r = rs_visibility_states_do_single_vis_check(from, to, all);
    rg_snap_mid(&snap);
    M.cpp[F_DO_SINGLE_VIS_CHECK]++;
    int v = cpp_do_single_vis_check(from, to, all);
    rg_ck_i(&k, "result", r, v);
    char a[80], b[80], what[192];
    node_text(a, sizeof a, from);
    node_text(b, sizeof b, to);
    snprintf(what, sizeof what, "from %s to %s all %d", a, b, (int)all);
    finish(&k, what);
    return v;
}
void determine_point_visibility(const vector2 *pt, int layer)
{
    RG_NESTED(&M, F_DETERMINE_POINT_VISIBILITY, cpp_determine_point_visibility(pt, layer));
    rg_check k;
    rg_begin(&k, &M, F_DETERMINE_POINT_VISIBILITY);
    snap_vis(true);
    rs_visibility_states_determine_point_visibility(pt, layer);
    rg_snap_mid(&snap);
    M.cpp[F_DETERMINE_POINT_VISIBILITY]++;
    cpp_determine_point_visibility(pt, layer);
    char what[96];
    snprintf(what, sizeof what, "pt %08x %08x layer %d", rg_fbits(pt->x), rg_fbits(pt->y), layer);
    finish(&k, what);
}
bool pathvis_bsp_contains(const vector2 *pt, pf_bsp *node)
{
    RG_NESTED(&M, F_BSP_CONTAINS, cpp_pathvis_bsp_contains(pt, node));
    rg_check k;
    rg_begin(&k, &M, F_BSP_CONTAINS);
    bool r = rs_visibility_states_pathvis_bsp_contains(pt, node);
    M.cpp[F_BSP_CONTAINS]++;
    bool v = cpp_pathvis_bsp_contains(pt, node);
    rg_ck_i(&k, "result", r, v);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s pt %08x %08x", k.why, rg_fbits(pt->x), rg_fbits(pt->y));
    return v;
}

void game_change_level(const char *filename, void *arg) { RG_TRACE_ONLY(&M, F_GAME_CHANGE_LEVEL, cpp_game_change_level(filename, arg)); }
void cmd_us_open_demo() { RG_TRACE_ONLY(&M, F_CMD_US_OPEN_DEMO, cpp_cmd_us_open_demo()); }
void state_boot_enter() { RG_TRACE_ONLY(&M, F_STATE_BOOT_ENTER, cpp_state_boot_enter()); }
void build_stamp_show() { RG_TRACE_ONLY(&M, F_BUILD_STAMP_SHOW, cpp_build_stamp_show()); }
void state_boot_leave()
{
    RG_NESTED(&M, F_STATE_BOOT_LEAVE, cpp_state_boot_leave());
    rg_check k;
    rg_begin(&k, &M, F_STATE_BOOT_LEAVE);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, cursor_visible);
    rg_snap_save(&snap);
    rs_visibility_states_state_boot_leave();
    rg_snap_mid(&snap);
    M.cpp[F_STATE_BOOT_LEAVE]++;
    cpp_state_boot_leave();
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}
void state_boot_frame() { RG_TRACE_ONLY(&M, F_STATE_BOOT_FRAME, cpp_state_boot_frame()); }
void state_title_enter() { RG_TRACE_ONLY(&M, F_STATE_TITLE_ENTER, cpp_state_title_enter()); }
void state_title_frame() { RG_TRACE_ONLY(&M, F_STATE_TITLE_FRAME, cpp_state_title_frame()); }
void state_loadgame_enter() { RG_TRACE_ONLY(&M, F_STATE_LOADGAME_ENTER, cpp_state_loadgame_enter()); }
bool loadgame_level_list_cb(int event, int value) { RG_TRACE_ONLY(&M, F_LOADGAME_LEVEL_LIST_CB, cpp_loadgame_level_list_cb(event, value)); }
bool loadgame_list_dblclick_cb(int event, int value)
{
    RG_TRACE_ONLY(&M, F_LOADGAME_LIST_DBLCLICK_CB, cpp_loadgame_list_dblclick_cb(event, value));
}
bool loadgame_load_cb(int event, int value) { RG_TRACE_ONLY(&M, F_LOADGAME_LOAD_CB, cpp_loadgame_load_cb(event, value)); }
void state_loadgame_frame() { RG_TRACE_ONLY(&M, F_STATE_LOADGAME_FRAME, cpp_state_loadgame_frame()); }
void state_loadgame_leave() { RG_TRACE_ONLY(&M, F_STATE_LOADGAME_LEAVE, cpp_state_loadgame_leave()); }
#endif // RUST_VISIBILITY_STATES_CHECK

#endif // RUST_VISIBILITY_STATES_RETIRED
#endif // RUST_VISIBILITY_STATES
