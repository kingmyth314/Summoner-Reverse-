// The differential test of the Rust port's visibility_states module (2026-12-15, round 5:
// src/rust/notes/visibility_states.md; tools/rust-visibility_states-difftest.mjs builds and runs it). Not original
// code, no game files.
//
// All 25 ported functions run on random fake worlds, each case on the C++ reference body (cpp_<name>, the units
// compiled with RUST_VISIBILITY_STATES) and, from the same start, on the Rust export (rs_visibility_states_<name>).
// The units' public names (which the C++ bodies call) are bound to the C++ bodies here, so the C++ side is the C++
// alone; the Rust calls its own functions.
//
// The visibility worlds: up to three layers of the selected size class, each a ring of up to 20 graph points
// (integer grid positions, so that directions tie and points fall on one ray, or random floats of mixed magnitude),
// the ring's walls as the points' edges and as the cells' edges, random flags (PFN_NO_EDGES among them), random BSP
// trees of the three types, random pf_cur_size / pf_cur_layer (sometimes a layer with no graph), and the edge pool
// and lists either fresh, uninitialised, or prepared by the C++'s own make_initial_edge_tree and add_edge_node. The
// geometry unit (unnamed_pfgeom_0x4a4ee0.cpp, plain C++) gives the real seg2d tests. read_tsc and timer_get are
// mocks with a counter that restarts per side, so the cycle totals and the timing report are compared too.
// Compared: return values, the whole pathvis .bss, every node, the string buffer, and the ordered call log.
//
// The states worlds: the level names in level_info, conversation_save_table's slot names for a few levels, the
// level_script_table names, game_flags, the console flags and argument type, US_open_demo, build_stamp_pending,
// the load-game screen's objects; mocks for every call out (the game sequence, interface, music, objects, inventory,
// items, graphics, keys, the UI gadgets' members, file_find_files with real new / delete nodes, exit through a
// __builtin_longjmp), answering from a per-case stream that both sides replay identically. Compared: level_info, the
// flags and objects, the string buffer and the call log.
//
// What a fake world never holds: pathvis_alt_mode set (never written in the game), 51 or more points on one sweep ray
// (the C++ writes past its pending[50]), a BSP node of an unknown type (both loop for ever). The pool exhaustion
// (DebugError for ever) is reached: the mock longjmps out after the first DebugError and both logs must agree.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include "engine/rust/visibility_states_rust.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/console.h"
#include "vsdk/os/timer.h"
#include "vsdk/vfile/file.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/ui/ui.h"
#include "vsdk/ui/ui_gadgets.h"
#include "vsdk/ui/window.h"
#include "engine/objects/objects.h"
#include "engine/gamesound/gamesound.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/conversation.h"
#include "levelscripts/savegame.h"
#include "summoner/summoner.h"
#include "summoner/level_info.h"
#include "summoner/interface/interface.h"

// ---- a small generator (xorshift): the world, and the mocks' answers (reset per side) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static float rnd_f(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / 16777216.0f; }
static uint64_t ans_state;
static uint32_t ans() { ans_state ^= ans_state << 13; ans_state ^= ans_state >> 7; ans_state ^= ans_state << 17; return (uint32_t)ans_state; }

// ---- the call log ----
static char call_log[1 << 16];
static size_t log_len;
static void logf(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int n = vsnprintf(call_log + log_len, sizeof call_log - log_len, fmt, ap);
    va_end(ap);
    if (n > 0 && log_len + n < sizeof call_log)
        log_len += n;
}
static const char *s_or(const char *s) { return s ? s : "(null)"; }
static unsigned fbits(float f) { unsigned u; memcpy(&u, &f, 4); return u; }

// ---- the snapshot of everything compared ----
struct range { void *p; size_t n; const char *name; };
static range ranges[64];
static int nranges;
static size_t snap_total;
static void add_range(void *p, size_t n, const char *name)
{
    ranges[nranges].p = p;
    ranges[nranges].n = n;
    ranges[nranges].name = name;
    nranges++;
    snap_total += n;
}
#define ADD(v) add_range((void *)&(v), sizeof(v), #v)
static unsigned char snap0[1 << 18], snap_cpp[1 << 18], snap_rs[1 << 18];
static void save_to(unsigned char *b)
{
    size_t o = 0;
    for (int i = 0; i < nranges; i++) {
        memcpy(b + o, ranges[i].p, ranges[i].n);
        o += ranges[i].n;
    }
}
static void restore_from(const unsigned char *b)
{
    size_t o = 0;
    for (int i = 0; i < nranges; i++) {
        memcpy(ranges[i].p, b + o, ranges[i].n);
        o += ranges[i].n;
    }
}
static bool compare_snaps(char *why, size_t cap)
{
    size_t o = 0;
    for (int i = 0; i < nranges; i++) {
        if (memcmp(snap_cpp + o, snap_rs + o, ranges[i].n)) {
            size_t k = 0;
            while (snap_cpp[o + k] == snap_rs[o + k])
                k++;
            snprintf(why, cap, "%s +0x%zx cpp %02x rs %02x", ranges[i].name, k, snap_cpp[o + k], snap_rs[o + k]);
            return false;
        }
        o += ranges[i].n;
    }
    return true;
}

// ---- the visibility world ----
enum { NPT = 20, NLAY = 3, NBSP = 48, NXPT = 16 };
static vector2 positions[NLAY][NPT];
static vector2 extra_pts[NXPT];
static pf_vis_node nodes[NLAY][NPT];
static pf_edge ring_edges[NLAY][NPT];
static pf_cell cells[NLAY][4];
static pf_bsp bsps[NBSP];
static int nbsp;
static pf_vis_node fake_origin;
static vector2 query_pt;

static float coord(bool grid)
{
    if (grid)
        return (float)(rnd_in(17) - 8);
    switch (rnd_in(3)) {
    case 0: return rnd_f(-10.0f, 10.0f);
    case 1: return rnd_f(-1000.0f, 1000.0f);
    default: return rnd_f(-0.01f, 0.01f) + (float)(rnd_in(5) - 2) * 128.0f;
    }
}
static pf_bsp *random_bsp(int depth, int layer)
{
    if (nbsp >= NBSP || (depth > 0 && rnd_in(4) == 0))
        return NULL;
    pf_bsp *b = &bsps[nbsp++];
    int t = depth >= 4 ? 3 : 1 + rnd_in(3);
    b->type = t;
    if (t == 1)
        b->data = rnd_in(2) ? (void *)&positions[layer][rnd_in(NPT)] : (void *)&extra_pts[rnd_in(NXPT)];
    else if (t == 2)
        b->data = &ring_edges[layer][rnd_in(NPT)];
    else
        b->data = NULL;
    b->front = t == 3 ? NULL : random_bsp(depth + 1, layer);
    b->back = t == 3 ? NULL : random_bsp(depth + 1, layer);
    return b;
}
static int layer_count[NLAY];
static void random_vis_world()
{
    bool grid = rnd_in(3) != 0;
    memset(pf_graphs, 0, sizeof pf_graphs);
    memset(nodes, 0, sizeof nodes);
    memset(cells, 0, sizeof cells);
    memset(bsps, 0, sizeof bsps);
    nbsp = 0;
    pf_cur_size = rnd_in(3);
    pf_cur_layer = rnd_in(8) == 0 ? 5 : rnd_in(NLAY);
    for (int i = 0; i < NXPT; i++)
        extra_pts[i] = vector2(coord(grid), coord(grid));
    for (int l = 0; l < NLAY; l++) {
        int k = rnd_in(4) == 0 ? 0 : 3 + rnd_in(NPT - 2);
        if (k > NPT)
            k = NPT;
        layer_count[l] = k;
        for (int i = 0; i < NPT; i++) {
            positions[l][i] = vector2(coord(grid), coord(grid));
            if (i > 0 && rnd_in(6) == 0)
                positions[l][i] = positions[l][rnd_in(i)];     // the same place twice
        }
        for (int i = 0; i < k; i++) {
            pf_edge *e = &ring_edges[l][i];
            e->a = &positions[l][i];
            e->b = &positions[l][(i + 1) % k];
            e->flags = 0;
            e->search_id = 0;
        }
        for (int i = 0; i < k; i++) {
            pf_vis_node *n = &nodes[l][i];
            n->pos = &positions[l][i];
            n->flags = (ushort)(rnd() & 0x3ff & ~(rnd_in(5) ? PFN_NO_EDGES : 0));
            n->layer = (short)(rnd_in(10) == 0 ? (l + 1) % NLAY : l);
            n->edges[0] = &ring_edges[l][(i + k - 1) % k];
            n->edges[1] = &ring_edges[l][i];
            n->next_open = rnd_in(2) ? &nodes[l][rnd_in(k)] : NULL;
            n->f = rnd_f(-2.0f, 2.0f);
            n->g = rnd_f(0.0f, 5.0f);
        }
        pf_graph *g = &pf_graphs[pf_cur_size][l];
        g->count = k;
        g->points = k ? nodes[l] : NULL;
        // Cells: slices of the ring's walls.
        int ncell = k ? 1 + rnd_in(4) : 0, at = 0;
        pf_cell *prev = NULL;
        for (int c = 0; c < ncell; c++) {
            pf_cell *cell = &cells[l][c];
            int left = k - at;
            int n = c == ncell - 1 ? left : rnd_in(left + 1);
            cell->num_edges = n;
            cell->edges = &ring_edges[l][at];
            at += n;
            if (prev)
                prev->next = cell;
            else
                g->cells = cell;
            prev = cell;
        }
        g->bsp = random_bsp(0, l);
    }
    query_pt = vector2(coord(grid), coord(grid));
}
static vector2 *random_point_ptr()
{
    int l = rnd_in(NLAY);
    if (layer_count[l] && rnd_in(3) == 0)
        return &positions[l][rnd_in(layer_count[l])];
    if (rnd_in(2))
        return &extra_pts[rnd_in(NXPT)];
    return &query_pt;
}
static pf_vis_node *random_node()
{
    for (int tries = 0; tries < 8; tries++) {
        int l = rnd_in(NLAY);
        if (layer_count[l])
            return &nodes[l][rnd_in(layer_count[l])];
    }
    return &fake_origin;
}
static pathvis_edge *random_list_edge(int layer)
{
    pathvis_edge *h = &pathvis_edge_lists[layer];
    int n = 0;
    for (pathvis_edge *e = h->next; e && e != h; e = e->next)
        n++;
    if (!n)
        return NULL;
    int k = rnd_in(n);
    pathvis_edge *e = h->next;
    while (k--)
        e = e->next;
    return e;
}
static void reset_pathvis()
{
    memset(pathvis_edge_lists, 0, sizeof pathvis_edge_lists);
    memset(pathvis_edge_pool, 0, sizeof pathvis_edge_pool);
    memset(&pathvis_free_edges, 0, sizeof pathvis_free_edges);
    pathvis_edge_cycles = pathvis_tree_cycles = pathvis_sort_cycles = pathvis_segment_cycles = 0;
    pathvis_ray_clear = rnd_in(2);
    pathvis_pending_edge = NULL;
    pathvis_edge_tag = rnd_in(4) == 0 ? 7 : 0;
    pathvis_origin = &query_pt;
    pathvis_target = random_point_ptr();
    pathvis_alt_mode = false;
    pathvis_edge_pool_inited = 0;
    for (int l = 0; l < PF_MAX_LAYERS; l++)
        list_init(&pathvis_edge_lists[l]);
}
// The edge lists of a random point, built by the C++ (the start state of the list functions).
static void prepare_lists()
{
    vector2 p(coord(true), coord(true));
    cpp_make_initial_edge_tree(rnd_in(2) ? &p : random_point_ptr());
}

// ---- the mocks' state (reset per side) ----
static __int64 tsc_clock;
static int ms_clock;
static void *jmp[5];
static bool jmp_armed;
static int debug_errors;

// ---- the C++ public names: the C++ bodies (the C++ side is the C++ alone) ----
pf_vis_node *sort_points_clockwise(const vector2 *pt) { return cpp_sort_points_clockwise(pt); }
void make_initial_edge_tree(const vector2 *pt) { cpp_make_initial_edge_tree(pt); }
pathvis_edge *pathvis_add_edge_node() { return cpp_pathvis_add_edge_node(); }
void pathvis_edge_pool_init() { cpp_pathvis_edge_pool_init(); }
void pathvis_insert_sorted(pathvis_edge *e, int layer) { cpp_pathvis_insert_sorted(e, layer); }
void add_or_remove_edge(pf_edge *edge, int layer, vector2 *pos) { cpp_add_or_remove_edge(edge, layer, pos); }
void pathvis_free_edge_node(pathvis_edge *e) { cpp_pathvis_free_edge_node(e); }
void pathvis_insert_by_side(pathvis_edge *e, int layer) { cpp_pathvis_insert_by_side(e, layer); }
int do_single_vis_check(pf_vis_node *from, pf_vis_node *to, bool all) { return cpp_do_single_vis_check(from, to, all); }
void determine_point_visibility(const vector2 *pt, int layer) { cpp_determine_point_visibility(pt, layer); }
bool pathvis_bsp_contains(const vector2 *pt, pf_bsp *node) { return cpp_pathvis_bsp_contains(pt, node); }
void game_change_level(const char *filename, void *arg) { cpp_game_change_level(filename, arg); }
void cmd_us_open_demo() { cpp_cmd_us_open_demo(); }
void state_boot_enter() { cpp_state_boot_enter(); }
void build_stamp_show() { cpp_build_stamp_show(); }
void state_boot_leave() { cpp_state_boot_leave(); }
void state_boot_frame() { cpp_state_boot_frame(); }
void state_title_enter() { cpp_state_title_enter(); }
void state_title_frame() { cpp_state_title_frame(); }
void state_loadgame_enter() { cpp_state_loadgame_enter(); }
bool loadgame_level_list_cb(int event, int value) { return cpp_loadgame_level_list_cb(event, value); }
bool loadgame_list_dblclick_cb(int event, int value) { return cpp_loadgame_list_dblclick_cb(event, value); }
bool loadgame_load_cb(int event, int value) { return cpp_loadgame_load_cb(event, value); }
void state_loadgame_frame() { cpp_state_loadgame_frame(); }
void state_loadgame_leave() { cpp_state_loadgame_leave(); }

// ---- the mocks: visibility ----
int read_tsc() { return (int)(tsc_clock += 7 + (ans() & 3)); }
int timer_get(int scale) { logf("timer_get(%d)\n", scale); return ms_clock += 1 + (int)(ans() & 1); }
void DebugError(const char *file, int line, const char *msg)
{
    logf("DebugError(%s, %d, %s)\n", s_or(file), line, s_or(msg));
    debug_errors++;
    if (jmp_armed)
        __builtin_longjmp(jmp, 1);
}

// ---- the mocks: states ----
enum { NENTRY = 64 };
struct alignas(16) entry_slot { unsigned char bytes[sizeof(ui_listbox_entry)]; };
static entry_slot entries[NENTRY];
static int nentries;
static ui_listbox_entry *entry(int i) { return (ui_listbox_entry *)entries[i].bytes; }
static int entry_index(const void *p)
{
    for (int i = 0; i < NENTRY; i++)
        if (p == entry(i))
            return i;
    return p ? -2 : -1;
}
static const char *const level_names[] = { "masad", "catacombs", "sewer", "lenele1b", "Masad", "orenia" };
static char slot_names[8][16];
static int files_found;
static int stamp_status;
static int screen_w, screen_h;

int level_script_find(const char *name)
{
    int r = -1;
    for (int i = 0; i < 6; i++)
        if (name && !strcmp(name, level_names[i]))
            r = i == 0 ? 3 : i == 4 ? 7 : i;
    logf("level_script_find(%s) = %d\n", s_or(name), r);
    return r;
}
int savegame::pending_load_length() { int r = (int)(ans() % 3 == 0); logf("pending_load_length = %d\n", r); return r; }
static int seq_state, seq_prev;
void gameseq_set_state(int s) { logf("gameseq_set_state(%d)\n", s); }
int gameseq_get_state() { logf("gameseq_get_state = %d\n", seq_state); return seq_state; }
int gameseq_get_prev_state() { logf("gameseq_get_prev_state = %d\n", seq_prev); return seq_prev; }
void process_command(int t) { logf("process_command(%#x)\n", t); }
void print_to_console(const char *text, int flags) { logf("print_to_console(%s, %d)\n", s_or(text), flags); }
void cursor_set_type(int bm) { logf("cursor_set_type(%d)\n", bm); }
void input_flush() { logf("input_flush\n"); }
void interface_set_screen(int id, void *arg) { logf("interface_set_screen(%d, %p)\n", id, arg); }
int interface_frame(int key) { logf("interface_frame(%d)\n", key); return (int)(ans() & 1); }
void interface_draw() { logf("interface_draw\n"); }
int PollInputEvents()
{
    static const int keys[] = { 0, 0x01, 0x1c, 0x20, 0x39 };
    int k = keys[ans() % 5];
    logf("PollInputEvents = %d\n", k);
    return k;
}
int build_stamp_check() { logf("build_stamp_check = %d\n", stamp_status); return stamp_status; }
void build_stamp_get_name(char *out, int size) { logf("build_stamp_get_name(%d)\n", size); strcpy(out, "Tester"); }
void gr_clear() { logf("gr_clear\n"); }
void gr_set_color(int r, int g, int b, int a) { logf("gr_set_color(%d,%d,%d,%d)\n", r, g, b, a); }
void gr_string(int x, int y, const char *s, int font, gr::Mode mode) { logf("gr_string(%d,%d,%s,%d)\n", x, y, s_or(s), font); }
void gr_flip() { logf("gr_flip\n"); }
int key_inkey() { int k = ans() % 3 == 0 ? 0x1c : 0; logf("key_inkey = %d\n", k); return k; }
extern "C" void difftest_exit(int code)
{
    logf("exit(%d)\n", code);
    if (jmp_armed)
        __builtin_longjmp(jmp, 1);
    abort();
}
int music_find_by_name(const char *name) { logf("music_find_by_name(%s)\n", s_or(name)); return 5; }
void music_play(int index, bool loop) { logf("music_play(%d, %d)\n", index, (int)loop); }
void objects_reset() { logf("objects_reset\n"); }
void party_inventory_reset() { logf("party_inventory_reset\n"); }
void items_reset_for_new_game() { logf("items_reset_for_new_game\n"); }
void gr_set_vsync(bool on) { logf("gr_set_vsync(%d)\n", (int)on); }
int gr_screen_width() { logf("gr_screen_width\n"); return screen_w; }
int gr_screen_height() { logf("gr_screen_height\n"); return screen_h; }
int ui_process(int key, bool clear) { logf("ui_process(%d, %d)\n", key, (int)clear); return 0; }
void ui_draw(void (*cb)()) { logf("ui_draw(%p)\n", (void *)cb); }

static const char *obj_name(const void *p)
{
    if (p == &loadgame_window) return "window";
    if (p == &loadgame_level_listbox) return "levels";
    if (p == &loadgame_save_listbox) return "saves";
    if (p == &loadgame_title_static) return "title";
    if (p == &loadgame_load_button) return "load";
    if (p == &loadgame_cancel_button) return "cancel";
    return "?";
}
void ui_window::init(int x, int y, int w, int h, int id, int flags) { logf("%s.init(%d,%d,%d,%d,%d,%d)\n", obj_name(this), x, y, w, h, id, flags); }
void ui_window::dtor() { logf("%s.dtor\n", obj_name(this)); }
void ui_button::create(ui_element *win, int x, int y, int w, int h, int id, int flags, bool owned)
{
    logf("%s.create(%s,%d,%d,%d,%d,%d,%d,%d)\n", obj_name(this), obj_name(win), x, y, w, h, id, flags, (int)owned);
}
void ui_button::set_text(const char *t) { logf("%s.set_text(%s)\n", obj_name(this), s_or(t)); }
void ui_button::press() { logf("%s.press\n", obj_name(this)); }
void ui_gadget::set_focus() { logf("%s.set_focus\n", obj_name(this)); }
void ui_static::create(ui_element *win, int x, int y, int w, int h, int id, bool owned)
{
    logf("%s.create(%s,%d,%d,%d,%d,%d,%d)\n", obj_name(this), obj_name(win), x, y, w, h, id, (int)owned);
}
void ui_listbox::create(ui_element *win, int x, int y, int w, int h, int cw, int ch, int id, int flags, bool owned)
{
    logf("%s.create(%s,%d,%d,%d,%d,%d,%d,%d,%#x,%d)\n", obj_name(this), obj_name(win), x, y, w, h, cw, ch, id, flags, (int)owned);
}
ui_listbox_entry *ui_listbox::add_entry(const char *text, int font, int indent, int wrap, int spacing)
{
    logf("%s.add_entry(%s,%d,%d,%d,%d) = %d\n", obj_name(this), s_or(text), font, indent, wrap, spacing, nentries);
    if (nentries >= NENTRY)
        return NULL;
    ui_listbox_entry *e = entry(nentries++);
    e->text = (char *)text;
    return e;
}
void ui_listbox::select_entry(ui_listbox_entry *e, bool scroll) { logf("%s.select_entry(%d,%d)\n", obj_name(this), entry_index(e), (int)scroll); }
bool ui_listbox::select_by_text(const char *t, bool scroll)
{
    logf("%s.select_by_text(%s,%d)\n", obj_name(this), s_or(t), (int)scroll);
    return true;
}
ui_listbox_entry *ui_listbox::find_by_text(const char *t)
{
    ui_listbox_entry *r = NULL;
    for (int i = 0; i < nentries; i++)
        if (t && entry(i)->text && !strcmp(entry(i)->text, t)) {
            r = entry(i);
            break;
        }
    logf("%s.find_by_text(%s) = %d\n", obj_name(this), s_or(t), entry_index(r));
    return r;
}
ui_listbox_entry *ui_listbox::get_selected()
{
    // Never NULL for the level list's select event (the C++ would crash there, as the original).
    ui_listbox_entry *r = nentries ? entry((int)(ans() % (unsigned)nentries)) : NULL;
    logf("%s.get_selected = %d\n", obj_name(this), entry_index(r));
    return r;
}
void ui_listbox::clear() { logf("%s.clear\n", obj_name(this)); }
void file_find_files(file_find_list *list, int path_id, const char *pattern, int flags, void *callback)
{
    logf("file_find_files(%d,%s,%d,%p) = %d\n", path_id, s_or(pattern), flags, callback, files_found);
    file_find_node *head = (file_find_node *)list;
    list->next = list->prev = head;
    for (int i = 0; i < files_found; i++) {
        file_find_node *n = new file_find_node;
        memset(n, 0, sizeof *n);
        snprintf(n->name, sizeof n->name, "%s", level_names[(i + files_found) % 6]);
        n->prev = list->prev;
        n->next = head;
        list->prev->next = n;
        list->prev = n;
    }
}

// The heap of file_find_files' nodes: a bump arena that restarts per side, so both sides' nodes (and the entry
// texts that point into them) have the same addresses. operator delete frees nothing.
alignas(16) static unsigned char heap[1 << 16];
static size_t heap_used;
void *operator new(size_t n)
{
    void *p = heap + heap_used;
    heap_used = (heap_used + n + 15) & ~(size_t)15;
    if (heap_used > sizeof heap)
        abort();
    return p;
}
void operator delete(void *) noexcept {}

// The glue's own names of the three callbacks (llvm-objcopy renamed its public names, references included): the
// callback fields the Rust's shim stores are mapped back to the public names before the comparison.
extern "C" bool difftest_glue__Z16loadgame_load_cbii(int, int);
extern "C" bool difftest_glue__Z22loadgame_level_list_cbii(int, int);
extern "C" bool difftest_glue__Z25loadgame_list_dblclick_cbii(int, int);
static void map_callbacks()
{
    void *from[3] = { (void *)difftest_glue__Z16loadgame_load_cbii, (void *)difftest_glue__Z22loadgame_level_list_cbii,
                      (void *)difftest_glue__Z25loadgame_list_dblclick_cbii };
    void *to[3] = { (void *)loadgame_load_cb, (void *)loadgame_level_list_cb, (void *)loadgame_list_dblclick_cb };
    ui_element *els[4] = { &loadgame_level_listbox, &loadgame_save_listbox, &loadgame_load_button, &loadgame_cancel_button };
    for (int i = 0; i < 4; i++)
        for (int k = 0; k < 3; k++)
            if ((void *)els[i]->callback == from[k])
                els[i]->callback = (bool (*)(int, int))to[k];
}

// ---- the states world ----
static void random_states_world()
{
    memset(&level_info, 0, sizeof level_info);
    strcpy(level_filename, "oldlevel");
    strcpy(level_script_name, "oldscript");
    strcpy(level_prev_filename, "prev");
    level_entry_point = rnd_in(5);
    level_entered_by_load = rnd_in(2);
    memset(conversation_save_table, 0, sizeof conversation_save_table);
    for (int i = 0; i < 8; i++)
        snprintf(slot_names[i], sizeof slot_names[i], i == 3 ? "masad" : i == 5 ? "MASAD" : "slot%d", i);
    for (int lev = 0; lev < 10; lev++) {
        int first = rnd_in(9);    // 7 or 8: no slot
        for (int s = 0; s < 7; s++)
            if (s >= first && rnd_in(4))
                conversation_save_table[((lev * 7) + s) * 4] = slot_names[rnd_in(8)];
    }
    for (int i = 0; i < NUM_LEVEL_SCRIPTS; i++)
        level_script_table[i].name = i % 9 == 4 ? "catacombs" : level_names[i % 6];
    game_flags = (int)(rnd() & 0xff);
    cursor_visible = rnd_in(2);
    cursor_walk_bm = rnd_in(100);
    font_small = 3 + rnd_in(3);
    path_models_levels = rnd_in(20);
    calling_a_command_function = rnd_in(2);
    doing_help_for_comand = rnd_in(2);
    checking_status_for_command = rnd_in(2);
    arg_type = rnd() & 0xc1;
    US_open_demo = rnd_in(2);
    build_stamp_pending = rnd_in(3) ? 1 : 0;
    game_change_level_early = rnd_in(2);
    seq_state = rnd_in(3) == 0 ? 0 : 2 + rnd_in(3);
    seq_prev = rnd_in(2) ? 14 : rnd_in(16);
    int st[] = { 3, 3, 0, 1, 2 };
    stamp_status = st[rnd_in(5)];
    files_found = rnd_in(3) ? 0 : 1 + rnd_in(4);
    screen_w = 640 + rnd_in(4) * 160;
    screen_h = 480 + rnd_in(4) * 120;
    memset(entries, 0, sizeof entries);
    nentries = 0;
    // Entries that exist before the call (a list already filled).
    int pre = rnd_in(4);
    for (int i = 0; i < pre; i++)
        entry(nentries++)->text = (char *)level_names[rnd_in(6)];
}

// ---- the functions ----
enum {
    T_SORT, T_TREE, T_ADD_NODE, T_POOL_INIT, T_INSERT_SORTED, T_ADD_OR_REMOVE, T_FREE_NODE, T_INSERT_BY_SIDE, T_VIS_CHECK,
    T_DETERMINE, T_BSP, T_CHANGE_LEVEL, T_US_OPEN_DEMO, T_BOOT_ENTER, T_STAMP, T_BOOT_LEAVE, T_BOOT_FRAME, T_TITLE_ENTER,
    T_TITLE_FRAME, T_LOAD_ENTER, T_LEVEL_LIST_CB, T_DBLCLICK_CB, T_LOAD_CB, T_LOAD_FRAME, T_LOAD_LEAVE, T_COUNT
};
static const char *const names[T_COUNT] = {
    "sort_points_clockwise", "make_initial_edge_tree", "pathvis_add_edge_node", "pathvis_edge_pool_init",
    "pathvis_insert_sorted", "add_or_remove_edge", "pathvis_free_edge_node", "pathvis_insert_by_side",
    "do_single_vis_check", "determine_point_visibility", "pathvis_bsp_contains", "game_change_level",
    "cmd_us_open_demo", "state_boot_enter", "build_stamp_show", "state_boot_leave", "state_boot_frame",
    "state_title_enter", "state_title_frame", "state_loadgame_enter", "loadgame_level_list_cb",
    "loadgame_list_dblclick_cb", "loadgame_load_cb", "state_loadgame_frame", "state_loadgame_leave",
};
static unsigned long long calls[T_COUNT], diffs[T_COUNT];

// One case's arguments (chosen before either side runs).
struct args_t {
    vector2 *pt;
    int layer, i0, i1;
    pathvis_edge *e;
    pf_edge *edge;
    vector2 *pos;
    pf_vis_node *from, *to;
    bool all;
    pf_bsp *bsp;
    const char *name;
    void *arg;
};
static __attribute__((noinline)) long long run_side_jump(int t, const args_t &a, bool rust)
{
    long long r = 0;
    heap_used = 0;
    jmp_armed = true;
    if (__builtin_setjmp(jmp)) {
        jmp_armed = false;
        return -99;
    }
    switch (t) {
    case T_SORT: r = (long long)(intptr_t)(rust ? rs_visibility_states_sort_points_clockwise(a.pt) : cpp_sort_points_clockwise(a.pt)); break;
    case T_TREE: rust ? rs_visibility_states_make_initial_edge_tree(a.pt) : cpp_make_initial_edge_tree(a.pt); break;
    case T_ADD_NODE: r = (long long)(intptr_t)(rust ? rs_visibility_states_pathvis_add_edge_node() : cpp_pathvis_add_edge_node()); break;
    case T_POOL_INIT: rust ? rs_visibility_states_pathvis_edge_pool_init() : cpp_pathvis_edge_pool_init(); break;
    case T_INSERT_SORTED: rust ? rs_visibility_states_pathvis_insert_sorted(a.e, a.layer) : cpp_pathvis_insert_sorted(a.e, a.layer); break;
    case T_ADD_OR_REMOVE:
        rust ? rs_visibility_states_add_or_remove_edge(a.edge, a.layer, a.pos) : cpp_add_or_remove_edge(a.edge, a.layer, a.pos);
        break;
    case T_FREE_NODE: rust ? rs_visibility_states_pathvis_free_edge_node(a.e) : cpp_pathvis_free_edge_node(a.e); break;
    case T_INSERT_BY_SIDE: rust ? rs_visibility_states_pathvis_insert_by_side(a.e, a.layer) : cpp_pathvis_insert_by_side(a.e, a.layer); break;
    case T_VIS_CHECK: r = rust ? rs_visibility_states_do_single_vis_check(a.from, a.to, a.all) : cpp_do_single_vis_check(a.from, a.to, a.all); break;
    case T_DETERMINE:
        rust ? rs_visibility_states_determine_point_visibility(a.pt, a.layer) : cpp_determine_point_visibility(a.pt, a.layer);
        break;
    case T_BSP: r = rust ? rs_visibility_states_pathvis_bsp_contains(a.pt, a.bsp) : cpp_pathvis_bsp_contains(a.pt, a.bsp); break;
    case T_CHANGE_LEVEL: rust ? rs_visibility_states_game_change_level(a.name, a.arg) : cpp_game_change_level(a.name, a.arg); break;
    case T_US_OPEN_DEMO: rust ? rs_visibility_states_cmd_us_open_demo() : cpp_cmd_us_open_demo(); break;
    case T_BOOT_ENTER: rust ? rs_visibility_states_state_boot_enter() : cpp_state_boot_enter(); break;
    case T_STAMP: rust ? rs_visibility_states_build_stamp_show() : cpp_build_stamp_show(); break;
    case T_BOOT_LEAVE: rust ? rs_visibility_states_state_boot_leave() : cpp_state_boot_leave(); break;
    case T_BOOT_FRAME: rust ? rs_visibility_states_state_boot_frame() : cpp_state_boot_frame(); break;
    case T_TITLE_ENTER: rust ? rs_visibility_states_state_title_enter() : cpp_state_title_enter(); break;
    case T_TITLE_FRAME: rust ? rs_visibility_states_state_title_frame() : cpp_state_title_frame(); break;
    case T_LOAD_ENTER: rust ? rs_visibility_states_state_loadgame_enter() : cpp_state_loadgame_enter(); break;
    case T_LEVEL_LIST_CB:
        r = rust ? rs_visibility_states_loadgame_level_list_cb(a.i0, a.i1) : cpp_loadgame_level_list_cb(a.i0, a.i1);
        break;
    case T_DBLCLICK_CB:
        r = rust ? rs_visibility_states_loadgame_list_dblclick_cb(a.i0, a.i1) : cpp_loadgame_list_dblclick_cb(a.i0, a.i1);
        break;
    case T_LOAD_CB: r = rust ? rs_visibility_states_loadgame_load_cb(a.i0, a.i1) : cpp_loadgame_load_cb(a.i0, a.i1); break;
    case T_LOAD_FRAME: rust ? rs_visibility_states_state_loadgame_frame() : cpp_state_loadgame_frame(); break;
    case T_LOAD_LEAVE: rust ? rs_visibility_states_state_loadgame_leave() : cpp_state_loadgame_leave(); break;
    }
    jmp_armed = false;
    return r;
}
// __builtin_longjmp does not bring back the callee-saved xmm6 to xmm15 (Win64), so after a fatal error the caller's float
// constants could be garbage and later cases tested other inputs than meant (found in gr2d's difftest by its mutants,
// 2026-12-18). Saved and restored around every case.
#define XMM_ALL(op) op(0, 6) op(16, 7) op(32, 8) op(48, 9) op(64, 10) op(80, 11) op(96, 12) op(112, 13) op(128, 14) op(144, 15)
#define XMM_OUT(at, n) "movaps %%xmm" #n ", " #at "(%0)\n\t"
#define XMM_IN(at, n) "movaps " #at "(%0), %%xmm" #n "\n\t"
static __attribute__((noinline)) long long run_side(int t, const args_t &a, bool rust)
{
    alignas(16) unsigned char keep[160];
    __asm__ volatile(XMM_ALL(XMM_OUT) : : "r"(keep) : "memory");
    long long r = run_side_jump(t, a, rust);
    __asm__ volatile(XMM_ALL(XMM_IN) : : "r"(keep) : "memory");
    return r;
}

static char log_cpp[sizeof call_log];
static size_t log_cpp_len;
static unsigned char objs_bytes[1];

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    rng_state = (argc > 2 ? strtoull(argv[2], NULL, 10) : 1) * 0x9E3779B97F4A7C15ull | 1;

    // What is compared (and restored between the sides).
    ADD(pathvis_edge_lists);
    ADD(pathvis_edge_pool);
    ADD(pathvis_free_edges);
    ADD(pathvis_edge_cycles);
    ADD(pathvis_ray_clear);
    ADD(pathvis_pending_edge);
    ADD(pathvis_tree_cycles);
    ADD(pathvis_edge_tag);
    ADD(pathvis_sort_cycles);
    ADD(pathvis_origin);
    ADD(pathvis_target);
    ADD(pathvis_segment_cycles);
    ADD(pathvis_alt_mode);
    ADD(pathvis_edge_pool_inited);
    ADD(nodes);
    ADD(positions);
    ADD(ring_edges);
    ADD(cells);
    ADD(bsps);
    ADD(fake_origin);
    ADD(pf_graphs);
    ADD(pf_cur_size);
    ADD(pf_cur_layer);
    add_range(string_buffer, 512, "string_buffer");
    ADD(level_info);
    ADD(game_flags);
    ADD(cursor_visible);
    ADD(US_open_demo);
    ADD(build_stamp_pending);
    ADD(game_change_level_early);
    ADD(level_entered_by_load);
    ADD(entries);
    ADD(nentries);
    add_range(&loadgame_window, sizeof loadgame_window, "loadgame_window");
    add_range(&loadgame_level_listbox, sizeof loadgame_level_listbox, "loadgame_level_listbox");
    add_range(&loadgame_save_listbox, sizeof loadgame_save_listbox, "loadgame_save_listbox");
    add_range(&loadgame_title_static, sizeof loadgame_title_static, "loadgame_title_static");
    add_range(&loadgame_load_button, sizeof loadgame_load_button, "loadgame_load_button");
    add_range(&loadgame_cancel_button, sizeof loadgame_cancel_button, "loadgame_cancel_button");
    if (snap_total > sizeof snap0) {
        printf("snapshot too large (%zu)\n", snap_total);
        return 2;
    }
    (void)objs_bytes;

    unsigned long long total_diffs = 0;
    for (long c = 0; c < cases; c++) {
        int t = (int)(c % T_COUNT);
        args_t a;
        memset(&a, 0, sizeof a);
        random_vis_world();
        reset_pathvis();
        random_states_world();
        tsc_clock = 1000;
        ms_clock = 50;
        ans_state = rnd() | 1;
        jmp_armed = false;
        // The start state of the function (built by the C++, the same for both sides).
        switch (t) {
        case T_SORT:
            a.pt = random_point_ptr();
            break;
        case T_TREE:
            if (rnd_in(2))
                cpp_pathvis_edge_pool_init();
            a.pt = random_point_ptr();
            break;
        case T_ADD_NODE:
        case T_POOL_INIT:
            if (rnd_in(3)) {
                cpp_pathvis_edge_pool_init();
                int k = rnd_in(8) == 0 ? 100 : rnd_in(30);
                for (int i = 0; i < k; i++)
                    cpp_pathvis_add_edge_node();
            }
            break;
        case T_INSERT_SORTED:
        case T_INSERT_BY_SIDE:
            prepare_lists();
            a.layer = rnd_in(NLAY);
            a.e = cpp_pathvis_add_edge_node();
            {
                pf_edge *src = &ring_edges[rnd_in(NLAY)][rnd_in(NPT)];
                a.e->a = src->a ? src->a : &extra_pts[0];
                a.e->b = src->b ? src->b : &extra_pts[1];
            }
            a.e->dist = rnd_in(3) ? rnd_f(0.0f, 8.0f) : (float)rnd_in(4);
            if (rnd_in(4) == 0) {
                pathvis_edge *p = random_list_edge(a.layer);
                if (p)
                    a.e->dist = p->dist;
            }
            break;
        case T_ADD_OR_REMOVE: {
            prepare_lists();
            a.layer = rnd_in(NLAY);
            int l = rnd_in(NLAY), k = layer_count[l] ? layer_count[l] : 1;
            a.edge = &ring_edges[l][rnd_in(k)];
            if (!a.edge->a) {
                a.edge->a = &extra_pts[2];
                a.edge->b = &extra_pts[3];
            }
            a.pos = rnd_in(4) ? (rnd_in(2) ? a.edge->a : a.edge->b) : &extra_pts[4];
            pathvis_target = a.pos;
            if (rnd_in(3) == 0) {
                // An edge already in the layer's list (the removal).
                pathvis_edge *p = random_list_edge(a.layer);
                if (p) {
                    a.edge->a = rnd_in(2) ? p->a : p->b;
                    a.edge->b = a.edge->a == p->a ? p->b : p->a;
                }
            }
            pathvis_pending_edge = rnd_in(2) ? random_list_edge(a.layer) : NULL;
            break;
        }
        case T_FREE_NODE:
            cpp_pathvis_edge_pool_init();
            a.e = cpp_pathvis_add_edge_node();
            if (rnd_in(4) == 0)
                pathvis_edge_pool_inited = 0;
            break;
        case T_VIS_CHECK:
            prepare_lists();
            fake_origin.pos = random_point_ptr();
            fake_origin.layer = (short)rnd_in(NLAY);
            a.from = rnd_in(3) ? random_node() : &fake_origin;
            a.to = random_node();
            a.all = rnd_in(2);
            if (!a.from->pos)
                a.from = &fake_origin;
            if (!a.to->pos)
                a.to = &fake_origin;
            break;
        case T_DETERMINE:
            a.pt = random_point_ptr();
            a.layer = rnd_in(NLAY);
            break;
        case T_BSP:
            a.pt = rnd_in(3) ? &query_pt : random_point_ptr();
            a.bsp = rnd_in(8) == 0 ? NULL : &bsps[nbsp ? rnd_in(nbsp) : 0];
            if (a.bsp && rnd_in(2)) {
                // A point near the node's split (the band of +-0.0001 and the side's last bits).
                static const float offs[] = { 0.0f, 0.00009f, -0.00009f, 0.00011f, -0.00011f, 1e-6f, -1e-6f };
                float o = offs[rnd_in(7)];
                if (a.bsp->type == 2 && ((pf_edge *)a.bsp->data)->a) {
                    pf_edge *sp = (pf_edge *)a.bsp->data;
                    float tt = rnd_f(-0.5f, 1.5f);
                    query_pt.x = sp->a->x + (sp->b->x - sp->a->x) * tt + o;
                    query_pt.y = sp->a->y + (sp->b->y - sp->a->y) * tt - o;
                    a.pt = &query_pt;
                } else if (a.bsp->type == 1) {
                    query_pt.x = ((vector2 *)a.bsp->data)->x + o;
                    a.pt = &query_pt;
                }
            }
            break;
        case T_CHANGE_LEVEL:
            a.name = level_names[rnd_in(6)];
            a.arg = rnd_in(3) == 0 ? (void *)"given" : NULL;
            break;
        case T_LEVEL_LIST_CB:
        case T_DBLCLICK_CB:
        case T_LOAD_CB: {
            static const int ev[] = { 0x0c, 0x18, 0x19, 5 };
            a.i0 = ev[rnd_in(4)];
            a.i1 = rnd_in(3);
            if (t == T_LEVEL_LIST_CB && a.i0 == 0x18 && nentries == 0)
                entry(nentries++)->text = (char *)level_names[rnd_in(6)];   // the C++ would read a NULL entry
            break;
        }
        default:
            break;
        }
        int ans_start = (int)(ans_state & 0x7fffffff);
        save_to(snap0);

        // The C++.
        log_len = 0;
        ans_state = (uint64_t)ans_start | 1;
        tsc_clock = 1000;
        ms_clock = 50;
        long long rc = run_side(t, a, false);
        save_to(snap_cpp);
        memcpy(log_cpp, call_log, log_len);
        log_cpp_len = log_len;
        // The Rust, from the same start.
        restore_from(snap0);
        log_len = 0;
        ans_state = (uint64_t)ans_start | 1;
        tsc_clock = 1000;
        ms_clock = 50;
        long long rr = run_side(t, a, true);
        map_callbacks();
        save_to(snap_rs);

        calls[t]++;
        char why[256];
        why[0] = 0;
        bool same = rc == rr;
        if (!same)
            snprintf(why, sizeof why, "result cpp %lld rs %lld", rc, rr);
        if (same && (log_len != log_cpp_len || memcmp(call_log, log_cpp, log_len))) {
            same = false;
            size_t k = 0;
            while (k < log_len && k < log_cpp_len && call_log[k] == log_cpp[k])
                k++;
            snprintf(why, sizeof why, "call log at %zu: cpp \"%.60s\" rs \"%.60s\"", k, log_cpp + k, call_log + k);
        }
        if (same && !compare_snaps(why, sizeof why))
            same = false;
        if (!same) {
            diffs[t]++;
            total_diffs++;
            if (diffs[t] <= 3)
                printf("case %ld %s differs: %s\n", c, names[t], why);
        }
        // Free what a side left in the find list (the C++ deletes every node; nothing to do here).
    }
    printf("per function:\n");
    for (int t = 0; t < T_COUNT; t++)
        printf("  %s %llu calls %llu differences\n", names[t], calls[t], diffs[t]);
    printf("visibility_states difftest: %ld cases, %llu differences\n", cases, total_diffs);
    return total_diffs ? 1 : 0;
}
