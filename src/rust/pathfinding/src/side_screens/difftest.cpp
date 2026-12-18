// The differential test of the Rust port's side_screens module (2026-12-17, round 9; src/rust/notes/side_screens.md): the
// 70 ported functions of game/new_journal.cpp, new_assess.cpp, new_tutorial.cpp and new_credits.cpp on random states, the
// C++ reference body (cpp_<name>, the units compiled with RUST_SIDE_SCREENS) against the Rust export
// (rs_side_screens_<name>), with stand-ins for every game function the units and the glue's shims call. Each stand-in
// logs its call (an id and its arguments: numbers, float bits, the contents of the strings it was given, an id for a
// colour, a quest, a character, a level object) and answers from a hash of the case seed and the call's position in the
// log, so two sides that make the same calls in the same order get the same answers and any other order shows. After
// each side the log, the return value, the out-arguments and the world (every .bss variable of the units, the level
// objects, the level pool offset) are kept; the world is written back before the other side runs. Built and run by
// tools/rust-side_screens-difftest.mjs. Made from the status difftest (round 8). Not original code; no game files.
//
//   side_screens-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include "engine/rust/side_screens_rust.h"
#include "vsdk/gr/gr.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/console.h"
#include "vsdk/os/memory.h"
#include "vsdk/parse/parse.h"
#include "vsdk/localize/localize.h"
#include "vsdk/math/quaternion.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "summoner/summoner.h"
#include "summoner/level_info.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_tutorial.h"
#include "summoner/player/player.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"

// ---- The units' data (defined by the units) ---------------------------------------------------------------------------

struct tut_entry {
    bool (*cond)();
    char ***pages;
    int num_pages, level, script, screen, x, y, w;
};
extern int journal_desc_line_count, journal_desc_scrollbar_x, journal_desc_scrollbar_y, journal_drag_start_y;
extern quest_info *journal_selected_quest, *journal_hover_quest;
extern int journal_mouse_mode, journal_drag_start_thumb, journal_list_scrollbar_size[2][2], journal_pressed_button;
extern RealtimeTimer journal_repeat_timer;
extern ui_button_state journal_buttons[19];
extern int journal_scrollbar_bm, journal_desc_scrollbar_w, journal_desc_scrollbar_h;
extern bool journal_list_scrollbar_visible[2], journal_desc_scrollbar_visible;
extern int journal_drag_scrollbar_index, journal_leave_flags, journal_list_scroll_pos[2], journal_scrollbar_bm_w;
extern int journal_scrollbar_bm_h, journal_thumb_pos[2][2], journal_list_count[2], journal_desc_first_line;
extern int assess_scrollbar_w, assess_scrollbar_h, assess_scrollbar_x, assess_scrollbar_y, assess_paused_game;
extern int assess_pressed_button, assess_scrollbar_bm_w, assess_scrollbar_bm_h;
extern screen_button assess_buttons[7];
extern int assess_scroll_pos;
extern RealtimeTimer assess_repeat_timer;
extern int assess_drag_start_thumb;
extern bool assess_scrollbar_visible;
extern int assess_scrollbar_bm, assess_line_count, assess_drag_start_y;
extern char assess_text[256];
extern int assess_mouse_mode;
extern bool tutorial_was_paused, tutorial_drawn;
extern int tutorial_page;
extern tut_entry *tutorial_current;
extern tut_entry tutorial_entries[5];
extern char *credits_lines;
extern int credits_left_align;
extern unsigned int credits_saved_mempool_offset;
extern int credits_line_count;
extern RealtimeTimer credits_timer;
extern int credits_bkgrnd_bm;
extern float credits_scroll_y;

// ---- The other units' data the units read (defined here) ---------------------------------------------------------------

int game_flags;
int game_mouse_x, game_mouse_y;
int resolution_index;
int ui_hires;
const char *ui_bitmap_suffix_tga[2] = { "640.tga", "1024.tga" };
int path_interface;
char *localize_strings[1000];
gr::Mode gr_bitmap_wrap_mode(1, 2, 3, 3, 0, 3);
gr::Mode gr_string_mode(3, 2, 3, 3, 0, 3);
float reported_frametime;
quest_info quest_table[MAX_QUESTS];
int quest_count;
int cur_level_index;
bool level_entered_by_load;
const int ui_frame_border[3] = { 2, 2, 2 };
const int ui_frame_inset_x[3] = { 8, 8, 8 };
const int ui_frame_inset_y[3] = { 5, 5, 5 };
Color ui_color_text, ui_color_highlight;
char **damage_type_loc_names[7];
char **resistance_level_names[6];

// ---- The call log and the answers ----------------------------------------------------------------------------------

static uint64_t case_seed;
static int call_no;
static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
static uint64_t ans(int id) { return mix(case_seed * 0x9e3779b97f4a7c15ull + (uint64_t)call_no * 1000003u + (uint64_t)id); }
static int ans_int(int id, int n) { return (int)(ans(id) % (uint64_t)n); }
static bool ans_bool(int id, int pct) { return (int)(ans(id) % 100) < pct; }
static float ans_float(int id, float lo, float hi) { return lo + (hi - lo) * (float)(ans(id) % 100000) / 100000.0f; }

#define LOG_MAX 8192
struct log_t {
    int n;
    uint64_t v[LOG_MAX];
};
static log_t *cur_log;
static void lg(uint64_t x)
{
    if (cur_log->n < LOG_MAX)
        cur_log->v[cur_log->n++] = x;
}
static uint64_t fb(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }
static uint64_t sh(const char *s)
{
    if (!s)
        return 0x5a5a;
    uint64_t h = 1469598103934665603ull;
    for (; *s; s++)
        h = (h ^ (unsigned char)*s) * 1099511628211ull;
    return h;
}
static uint64_t mb(gr::Mode m) { uint32_t u; memcpy(&u, &m, 4); return u; }
static void call(int id) { lg(0x1000 + id); call_no++; }

alignas(16) static unsigned char char_mem[3][sizeof(Character)];
alignas(16) static unsigned char player_mem[3][sizeof(Player)];
alignas(16) static unsigned char lobj_mem[4][sizeof(lobj)];
alignas(16) static unsigned char door_mem[sizeof(door_info)];
alignas(16) static char_info info_mem;
static item_info weapon;
static ItemType weapon_type;
alignas(16) static char credits_buf[0x2000];
static int move_dummy;

static uint64_t ptr_id(const void *p)
{
    for (int i = 0; i < 3; i++)
        if (p == char_mem[i])
            return 0xc0 + i;
    for (int i = 0; i < 3; i++)
        if (p == player_mem[i])
            return 0xd0 + i;
    for (int i = 0; i < 4; i++)
        if (p == lobj_mem[i])
            return 0xe0 + i;
    if (p == door_mem) return 0xe8;
    if (p == &living_list_inactive) return 0xcf;
    if (p == &party_list) return 0xdf;
    if (p >= (const void *)quest_table && p < (const void *)(quest_table + MAX_QUESTS))
        return 0x10000 + ((const quest_info *)p - quest_table);
    if (p == &journal_repeat_timer) return 0xf0;
    if (p == &assess_repeat_timer) return 0xf1;
    if (p == &credits_timer) return 0xf2;
    return p ? 0xbad : 0;
}
static uint64_t color_id(const Color *c)
{
    if (c == &ui_color_text) return 1;
    if (c == &ui_color_highlight) return 2;
    return 0xbad;
}

// ---- The stand-ins ---------------------------------------------------------------------------------------------------

static const float scales[] = { 1.0f, 2.5f, 1.3333334f, 0.625f, 1.40625f, 0.7f, 1.6f, 2.0833333f, 0.0f, 3.1f };

float ui_get_scale() { call(1); return scales[ans_int(1, 10)]; }
bool progress_update(int flags) { call(2); lg(flags); return ans_bool(1, 50); }
int bm_load(const char *name, int path_id, int unk)
{
    call(3); lg(sh(name)); lg(path_id); lg(unk);
    return ans_bool(1, 10) ? -1 : ans_int(2, 2800);
}
void bm_get_dimensions(int bm, int *w, int *h)
{
    call(4); lg(bm);
    *w = ans_int(1, 2049) - 1;
    *h = ans_int(2, 2049) - 1;
}
bool game_is_paused() { call(5); return ans_bool(1, 50); }
void game_pause(int a, int b) { call(6); lg(a); lg(b); }
void game_unpause() { call(7); }
void ui_screen_stop_player() { call(8); }
int savegame::get_quest_bit(int quest) { call(9); lg(quest); return ans_bool(1, 60); }
int quest_get_current_step(int quest) { call(10); lg(quest); return ans_bool(1, 15) ? -1 : ans_int(2, 12); }
void statscreen_refresh_anim(Character *c) { call(11); lg(ptr_id(c)); }
void shop_set_shopkeeper_from_char(void *c) { call(12); lg(ptr_id(c)); }
void interface_set_screen(int id, void *arg) { call(13); lg(id); lg(arg ? *(unsigned char *)arg : 0x100); }
void interface_close_screen() { call(14); }
int interface_get_screen() { call(15); return ans_bool(1, 60) ? 0 : ans_int(2, 22); }
int game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    call(16); lg(handle); lg(fb(volume)); lg(fb(pan)); lg(unused); lg(group);
    return ans_int(1, 100);
}
int sound_play_2d(int sound, float volume) { call(17); lg(sound); lg(fb(volume)); return ans_int(1, 100); }
bool ui_has_owner_character() { call(18); return ans_bool(1, 50); }
bool point_in_rect(int px, int py, int x, int y, int w, int h)
{
    call(19); lg(px); lg(py); lg(x); lg(y); lg(w); lg(h);
    return px >= x && px < x + w && py >= y && py < y + h;
}
bool mouse_was_pressed(int button) { call(20); lg(button); return ans_bool(1, 40); }
bool mouse_is_down(int button) { call(21); lg(button); return ans_bool(1, 50); }
void mouse_get_delta(int *dx, int *dy, int *dz)
{
    call(22);
    *dx = ans_int(1, 7) - 3;
    *dy = ans_int(2, 7) - 3;
    *dz = ans_bool(3, 40) ? 0 : ans_int(4, 5) - 2;
}
void mouse_flush() { call(23); }
RealtimeTimer::RealtimeTimer() { value = -1; }
void RealtimeTimer::invalidate() { call(24); lg(ptr_id(this)); value = -1; }
void RealtimeTimer::SetTimeout(int ms) { call(25); lg(ptr_id(this)); lg(ms); value = 1000 + ms; }
bool RealtimeTimer::valid() { call(26); lg(ptr_id(this)); return value >= 0; }
bool RealtimeTimer::elapsed() { call(27); lg(ptr_id(this)); return ans_bool(1, 50); }
int gr_split_str(int *len_array, int *offset_array, const char *s, int max_w, int max_lines, char ignore_char, int font)
{
    call(28); lg(sh(s)); lg(max_w); lg(max_lines); lg(ignore_char); lg(font);
    int n = (int)strlen(s), lines = ans_int(1, max_lines + 1);
    // Every slot up to max_lines is written (the callers read past `lines` only where the original reads its stack:
    // the notes), each piece inside the text or up to 2 past its end (strncpy pads).
    for (int i = 0; i < max_lines; i++) {
        int st = n ? ans_int(2 + i, n) : 0;
        offset_array[i] = st;
        len_array[i] = ans_int(40 + i, (n - st) + 3);
        if (len_array[i] > 250)
            len_array[i] = 250;
    }
    return lines;
}
int gr_get_font_height(int font) { call(29); lg(font); return ans_int(1, 40); }
void gr_get_string_size(int *out_w, int *out_h, const char *s, int len, int font)
{
    call(30); lg(sh(s)); lg(len); lg(font);
    *out_w = ans_int(1, 900) - 3;
    *out_h = ans_int(2, 40);
}
void gr_set_color(int r, int g, int b, int a) { call(31); lg(r); lg(g); lg(b); lg(a); }
void gr_set_color_ptr(Color *c) { call(32); lg(color_id(c)); }
void gr_set_alpha(int a) { call(33); lg(a); }
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode mode) { call(34); lg(x); lg(y); lg(sh(s)); lg(font); lg(mb(mode)); }
void ui_bitmap_scaled(int bm, int x, int y, gr::Mode mode) { call(35); lg(bm); lg(x); lg(y); lg(mb(mode)); }
void ui_gr_get_clip(int *x, int *y, int *w, int *h)
{
    call(36);
    *x = ans_int(1, 100); *y = ans_int(2, 100); *w = ans_int(3, 1000); *h = ans_int(4, 800);
}
namespace gr {
void ui_set_clip(int x, int y, int w, int h) { call(37); lg(x); lg(y); lg(w); lg(h); }
}
int ui_gr_screen_height() { call(38); return 480 + ans_int(1, 1000); }
void gr_fade_in(int ms) { call(39); lg(ms); }
void gr_fade_out(int ms) { call(40); lg(ms); }
char *gr_string_truncate_ellipsis(char *dest, const char *s, int max_w, int font)
{
    call(41); lg(sh(s)); lg(max_w); lg(font);
    snprintf(dest, 100, "%.*s..", ans_int(1, 20), s ? s : "");
    return dest;
}
char *localize_quest_name(const char *name)
{
    static char buf[2][64];
    static int k;
    call(42); lg(sh(name));
    k ^= 1;
    snprintf(buf[k], sizeof buf[k], "Q:%s", name ? name : "(null)");
    return buf[k];
}
char *localize_string_or_invalid(char **p)
{
    call(43); lg(p ? sh(*p) : 0x77);
    return p && *p ? *p : (char *)"INVALID";
}
void ui_draw_text_box(int x, int y, int w, int h) { call(44); lg(x); lg(y); lg(w); lg(h); }
void Character::get_display_name(char *buf)
{
    static const char *const n[] = { "Joseph", "Orenian Scout", "", "A very long display name of a monster" };
    call(45); lg(ptr_id(this));
    strcpy(buf, n[ans_int(1, 4)]);
}
int Character::get_max_stat(int stat) { call(46); lg(ptr_id(this)); lg(stat); return ans_int(1, 900) - 20; }
float living_combat::get_protection() { call(47); return ans_bool(1, 10) ? -0.0f : ans_float(2, -0.2f, 1.2f); }
float Character::get_resistance(int type) { call(48); lg(ptr_id(this)); lg(type); return ans_float(1, -1.0f, 2.0f); }
char *Character::get_name()
{
    static char n[2][32] = { "Orenian Scout#$npc002", "orenian scout#$NPC002" };
    static char other[] = "Guard";
    call(49); lg(ptr_id(this));
    int k = ans_int(1, 4);
    return k < 2 ? n[k] : other;
}
move_info *Character::get_current_move() { call(50); lg(ptr_id(this)); return ans_bool(1, 50) ? (move_info *)&move_dummy : NULL; }
void process_command(int arg_types) { call(51); lg(arg_types); }
void print_to_console(const char *text, int flags) { call(52); lg(sh(text)); lg(flags); }
int savegame::get_flag(int level, const char *name) { call(53); lg(level); lg(sh(name)); return ans_bool(1, 50); }
void savegame::set_flag(int level, const char *name, bool value) { call(54); lg(level); lg(sh(name)); lg(value); }
void savegame::two_stage_get(bool *open, bool *locked, lobj *obj)
{
    call(55); lg(ptr_id(obj));
    *open = ans_bool(1, 50);
    *locked = ans_bool(2, 50);
}
void savegame::two_stage_set(bool open, bool locked, lobj *obj) { call(56); lg(open); lg(locked); lg(ptr_id(obj)); }
int script_object_find(const char *name) { call(57); lg(sh(name)); return ans_int(1, 6) - 2; }
bool script_object_is_type5(int obj) { call(58); lg(obj); return ans_bool(1, 60); }
bool script_npc_near_player(const char *name, float dist) { call(59); lg(sh(name)); lg(fb(dist)); return ans_bool(1, 60); }
int lobj_find_by_name(const char *name) { call(60); lg(sh(name)); return ans_int(1, 4); }
door_info *door_from_lobj(lobj *l) { call(61); lg(ptr_id(l)); return (door_info *)door_mem; }
void quaternion::to_matrix_b(matrix *out) const
{
    call(62); lg(ptr_id(this) == 0xbad ? 0x100 : ptr_id(this));
    float *m = (float *)out;
    const float *q = (const float *)this;
    for (int i = 0; i < 9; i++)
        m[i] = q[i % 4] * (float)(i + 1);
}
void fx_disable_by_effect_name(const char *name) { call(63); lg(sh(name)); }
int level_script_find_index(int level, const char *name) { call(64); lg(level); lg(sh(name)); return ans_int(1, 3) - 1; }
int music_find_by_name(const char *name) { call(65); lg(sh(name)); return ans_int(1, 30) - 1; }
void music_play(int index, bool loop) { call(66); lg(index); lg(loop); }
void music_stop(int fade_ms) { call(67); lg(fade_ms); }
void movie_play(const char *name) { call(68); lg(sh(name)); }
void gameseq_set_state(int state) { call(69); lg(state); }
Character *living_from_handle(int handle) { call(70); lg(handle); return (Character *)char_mem[ans_int(1, 3)]; }
// credits_parse_table (C++, not ported; credits_init calls it): the table never opens here, so it calls credits_exit.
TextFile::TextFile() {}
TextFile::~TextFile() {}
int TextFile::Open(const char *name, int path_id) { call(71); lg(sh(name)); lg(path_id); return 1; }
void TextFile::Close() { call(72); }

// ---- The public names: the C++ bodies (the glue's own are renamed by the tool) -----------------------------------------

void journal_load_bitmaps() { cpp_journal_load_bitmaps(); }
void journal_init() { cpp_journal_init(); }
void journal_update_list_scrollbar(int list) { cpp_journal_update_list_scrollbar(list); }
void journal_select_quest(quest_info *quest) { cpp_journal_select_quest(quest); }
void journal_update_desc_scrollbar() { cpp_journal_update_desc_scrollbar(); }
void journal_leave() { cpp_journal_leave(); }
bool journal_mouse_in_panel(int x, int y) { return cpp_journal_mouse_in_panel(x, y); }
int journal_frame(int key) { return cpp_journal_frame(key); }
int journal_handle_click(int key) { return cpp_journal_handle_click(key); }
quest_info *journal_get_quest(int list, int n) { return cpp_journal_get_quest(list, n); }
void journal_list_page_up(int list) { cpp_journal_list_page_up(list); }
void journal_list_page_down(int list) { cpp_journal_list_page_down(list); }
void journal_desc_page_up() { cpp_journal_desc_page_up(); }
void journal_desc_page_down() { cpp_journal_desc_page_down(); }
void journal_button_action(int button) { cpp_journal_button_action(button); }
void journal_goto_shop_or_status() { cpp_journal_goto_shop_or_status(); }
void journal_goto_inventory() { cpp_journal_goto_inventory(); }
void journal_list_scroll_up(int list) { cpp_journal_list_scroll_up(list); }
void journal_list_scroll_down(int list) { cpp_journal_list_scroll_down(list); }
void journal_desc_scroll_up() { cpp_journal_desc_scroll_up(); }
void journal_desc_scroll_down() { cpp_journal_desc_scroll_down(); }
void journal_update_buttons() { cpp_journal_update_buttons(); }
void journal_drag_scrollbar() { cpp_journal_drag_scrollbar(); }
void journal_draw() { cpp_journal_draw(); }
void journal_draw_quest_list() { cpp_journal_draw_quest_list(); }
void journal_draw_description() { cpp_journal_draw_description(); }
void journal_draw_list_scrollbar(int list) { cpp_journal_draw_list_scrollbar(list); }
void journal_draw_desc_scrollbar() { cpp_journal_draw_desc_scrollbar(); }
void assess_load_bitmaps() { cpp_assess_load_bitmaps(); }
void assess_init(Character *target) { cpp_assess_init(target); }
void assess_format_info(Character *target) { cpp_assess_format_info(target); }
void assess_update_scrollbar() { cpp_assess_update_scrollbar(); }
void assess_leave() { cpp_assess_leave(); }
int assess_frame(int key) { return cpp_assess_frame(key); }
int assess_handle_click(int key) { return cpp_assess_handle_click(key); }
void assess_page_up() { cpp_assess_page_up(); }
void assess_page_down() { cpp_assess_page_down(); }
void assess_button_action(int id) { cpp_assess_button_action(id); }
void assess_scroll_up() { cpp_assess_scroll_up(); }
void assess_scroll_down() { cpp_assess_scroll_down(); }
void assess_update_buttons() { cpp_assess_update_buttons(); }
void assess_drag_scrollbar() { cpp_assess_drag_scrollbar(); }
void assess_draw() { cpp_assess_draw(); }
void assess_draw_text() { cpp_assess_draw_text(); }
void assess_draw_scrollbar() { cpp_assess_draw_scrollbar(); }
bool assess_mouse_in_panel(int x, int y) { return cpp_assess_mouse_in_panel(x, y); }
void cmd_Ignore_tutorial() { cpp_cmd_Ignore_tutorial(); }
bool tutorial_cond_basic_controls() { return cpp_tutorial_cond_basic_controls(); }
bool tutorial_cond_combat_part1() { return cpp_tutorial_cond_combat_part1(); }
bool tutorial_cond_combat_part2() { return cpp_tutorial_cond_combat_part2(); }
bool tutorial_cond_sewer_flece() { return cpp_tutorial_cond_sewer_flece(); }
bool tutorial_cond_ring() { return cpp_tutorial_cond_ring(); }
void tutorial_reset() { cpp_tutorial_reset(); }
void tutorial_show(int entry) { cpp_tutorial_show(entry); }
void tutorial_close() { cpp_tutorial_close(); }
void tutorial_layout(int *x, int *y, int *w, int *h, int *offsets, int *lengths) { cpp_tutorial_layout(x, y, w, h, offsets, lengths); }
bool tutorial_ok_hit_test() { return cpp_tutorial_ok_hit_test(); }
bool tutorial_frame(int key) { return cpp_tutorial_frame(key); }
void tutorial_draw() { cpp_tutorial_draw(); }
bool tutorial_is_active() { return cpp_tutorial_is_active(); }
bool tutorial_mouse_in_panel(int x, int y) { return cpp_tutorial_mouse_in_panel(x, y); }
void credits_init() { cpp_credits_init(); }
void credits_exit() { cpp_credits_exit(); }
void credits_get_line_size(int *w, int *h, char *s) { cpp_credits_get_line_size(w, h, s); }
void credits_leave() { cpp_credits_leave(); }
bool credits_mouse_in_panel(int x, int y) { return cpp_credits_mouse_in_panel(x, y); }
int credits_frame(int key) { return cpp_credits_frame(key); }
void credits_finish() { cpp_credits_finish(); }
void credits_draw() { cpp_credits_draw(); }
int credits_draw_lines(int w, int y, char *s) { return cpp_credits_draw_lines(w, y, s); }

// ---- The world ------------------------------------------------------------------------------------------------------

struct range { void *p; size_t n; };
#define R(v) { (void *)&(v), sizeof(v) }
static range ranges[] = {
    R(journal_desc_line_count), R(journal_desc_scrollbar_x), R(journal_desc_scrollbar_y), R(journal_selected_quest),
    R(journal_drag_start_y), R(journal_mouse_mode), R(journal_drag_start_thumb), R(journal_hover_quest),
    R(journal_list_scrollbar_size), R(journal_pressed_button), R(journal_repeat_timer), R(journal_buttons),
    R(journal_scrollbar_bm), R(journal_desc_scrollbar_w), R(journal_desc_scrollbar_h), R(journal_list_scrollbar_visible),
    R(journal_desc_scrollbar_visible), R(journal_drag_scrollbar_index), R(journal_leave_flags), R(journal_list_scroll_pos),
    R(journal_scrollbar_bm_w), R(journal_scrollbar_bm_h), R(journal_thumb_pos), R(journal_list_count),
    R(journal_desc_first_line),
    R(assess_scrollbar_w), R(assess_scrollbar_h), R(assess_scrollbar_x), R(assess_scrollbar_y), R(assess_paused_game),
    R(assess_pressed_button), R(assess_scrollbar_bm_w), R(assess_scrollbar_bm_h), R(assess_buttons), R(assess_scroll_pos),
    R(assess_repeat_timer), R(assess_drag_start_thumb), R(assess_scrollbar_visible), R(assess_scrollbar_bm),
    R(assess_line_count), R(assess_drag_start_y), R(assess_text), R(assess_mouse_mode),
    R(tutorial_was_paused), R(tutorial_drawn), R(tutorial_page), R(Ignore_tutorial), R(tutorial_current), R(tutorial_entries),
    R(credits_lines), R(credits_left_align), R(credits_saved_mempool_offset), R(credits_line_count), R(credits_timer),
    R(credits_bkgrnd_bm), R(credits_scroll_y),
    R(lobj_mem), R(level_mempool),
};
#undef R
static size_t world_size()
{
    size_t n = 0;
    for (auto &r : ranges)
        n += r.n;
    return n;
}
static void world_get(unsigned char *w)
{
    for (auto &r : ranges) {
        memcpy(w, r.p, r.n);
        w += r.n;
    }
}
static void world_set(const unsigned char *w)
{
    for (auto &r : ranges) {
        memcpy(r.p, w, r.n);
        w += r.n;
    }
}

static char strings[1000][40];
static char quest_names[MAX_QUESTS][24];
static char step_texts[12][80];
static uint64_t rng;
static uint64_t rnd() { rng = mix(rng + 0x9e3779b97f4a7c15ull); return rng; }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }
static const int keys[] = { 0, 0, 0, KEY_ESC, KEY_Q, KEY_B, KEY_I, KEY_R, KEY_SPACE, KEY_SPACE, 0x02, 0x11, 0x2f, 0x31, 0xd2 };
static tut_entry entries0[5];
static const char *const credit_prefixes[] = { "", "", "*", "-", "!", "@", "&", "^", "!&", "@*", "^*", "&*", "-*", "!^*" };

static void random_buttons(ui_button_state *b, int n)
{
    for (int i = 0; i < n; i++) {
        b[i].flags = rndi(8);
        b[i].bitmap = rndi(2801) - 1;
        b[i].x = rndi(1100) - 50;
        b[i].y = rndi(800) - 50;
        b[i].w = rndi(300);
        b[i].h = rndi(200);
    }
}
static void set_timer(RealtimeTimer *t)
{
    memset(t, 0, sizeof *t);
    *(int *)t = rndi(2) ? -1 : rndi(5000);
}
static quest_info *random_quest() { return rndi(5) == 0 ? NULL : &quest_table[rndi(quest_count > 0 ? quest_count : 1)]; }

static void random_world()
{
    game_flags = (int)(rnd() & 0x800f);
    resolution_index = rndi(3);
    ui_hires = rndi(2);
    path_interface = rndi(40);
    reported_frametime = (float)rndi(1000) / 3000.0f;
    uint32_t m = (uint32_t)rnd(); memcpy(&gr_bitmap_wrap_mode, &m, 4);
    m = (uint32_t)rnd(); memcpy(&gr_string_mode, &m, 4);
    quest_count = rndi(8) == 0 ? rndi(3) : rndi(40);
    for (int i = 0; i < MAX_QUESTS; i++) {
        quest_table[i].side_quest = (ubyte)(rndi(6) == 0 ? 2 : rndi(2));
        quest_table[i].name = rndi(20) ? quest_names[i] : NULL;
        for (int k = 0; k < 12; k++)
            quest_table[i].steps[k].text = step_texts[(i + k) % 12];
    }
    cur_level_index = rndi(30);
    level_entered_by_load = rndi(5) != 0;
    level_info.session_time = rndi(10) == 0 ? -1.0f : (float)rndi(100) / 50.0f;
    static const char *const scripts[] = { "masad", "sewer", "", "lpalaceint" };
    strcpy(level_info.script_name, scripts[rndi(4)]);
    level_mempool.offset = (unsigned)rnd() & 0xfffff;
    calling_a_command_function = rndi(2);
    doing_help_for_comand = rndi(3) == 0;
    checking_status_for_command = rndi(3) == 0;
    arg_type = rndi(2) ? (unsigned)rndi(0x100) : (unsigned)(rndi(4) == 0 ? 0 : (1u << rndi(8)));

    // journal
    random_buttons(journal_buttons, 19);
    journal_mouse_mode = rndi(5) - 1;
    {
        int pb = rndi(21) - 1;                        // -1..19; 18 left out (record 19 is past the array: notes)
        journal_pressed_button = pb == 18 ? 17 : pb;
    }
    journal_drag_scrollbar_index = rndi(4) == 0 ? 3 : rndi(3) - 1;
    journal_hover_quest = random_quest();
    journal_selected_quest = random_quest();
    for (int i = 0; i < 2; i++) {
        journal_list_count[i] = rndi(6) == 0 ? rndi(5) - 2 : rndi(30);
        journal_list_scroll_pos[i] = rndi(25) - 2;
        journal_thumb_pos[i][0] = rndi(1000); journal_thumb_pos[i][1] = rndi(700);
        journal_list_scrollbar_size[i][0] = rndi(40); journal_list_scrollbar_size[i][1] = rndi(300);
        journal_list_scrollbar_visible[i] = rndi(2);
    }
    journal_desc_line_count = rndi(6) == 0 ? rndi(4) - 1 : rndi(20);
    journal_desc_first_line = rndi(12) - 3;           // -3..8: the description draw reads split slots < 16 (notes)
    journal_desc_scrollbar_x = rndi(1000); journal_desc_scrollbar_y = rndi(700);
    journal_desc_scrollbar_w = rndi(40); journal_desc_scrollbar_h = rndi(300);
    journal_desc_scrollbar_visible = rndi(2);
    journal_scrollbar_bm = rndi(2800);
    journal_scrollbar_bm_w = rndi(40); journal_scrollbar_bm_h = 1 + rndi(40);   // never 0: the C++ divides by it
    journal_drag_start_y = rndi(800); journal_drag_start_thumb = rndi(800);
    journal_leave_flags = rndi(8);
    set_timer(&journal_repeat_timer);

    // assess
    random_buttons(assess_buttons, 7);
    assess_mouse_mode = rndi(5) - 1;
    {
        int pb = rndi(9) - 1;                         // -1..7; 6 left out (record 7 is past the array: notes)
        assess_pressed_button = pb == 6 ? 5 : pb;
    }
    assess_scroll_pos = rndi(20) - 2;
    assess_line_count = rndi(6) == 0 ? rndi(4) - 1 : rndi(20);
    assess_scrollbar_x = rndi(1000); assess_scrollbar_y = rndi(700); assess_scrollbar_w = rndi(40); assess_scrollbar_h = rndi(300);
    assess_scrollbar_visible = rndi(2);
    assess_scrollbar_bm = rndi(2800);
    assess_scrollbar_bm_w = rndi(40); assess_scrollbar_bm_h = 1 + rndi(40);
    assess_drag_start_y = rndi(800); assess_drag_start_thumb = rndi(800);
    assess_paused_game = rndi(4);
    for (int i = 0; i < 255; i++)
        assess_text[i] = (char)('a' + rndi(26));
    assess_text[rndi(255)] = 0;
    set_timer(&assess_repeat_timer);

    // tutorial
    for (int i = 0; i < 5; i++) {
        tutorial_entries[i] = entries0[i];
        if (rndi(10) == 0)
            tutorial_entries[i].pages = NULL;
        tutorial_entries[i].num_pages = rndi(6);
        tutorial_entries[i].level = rndi(3) ? entries0[i].level : rndi(30);
        tutorial_entries[i].script = rndi(3) - 1;
        tutorial_entries[i].screen = rndi(4) ? 0 : rndi(22);
        tutorial_entries[i].x = rndi(200); tutorial_entries[i].y = rndi(400); tutorial_entries[i].w = rndi(900);
    }
    if (rndi(3) == 0)
        cur_level_index = tutorial_entries[rndi(5)].level;
    tutorial_current = rndi(3) == 0 ? NULL : &tutorial_entries[rndi(5)];
    // The page index stays inside the current entry's own table (4, 4, 2, 3, 4 pages): the C++ reads pages[page]
    // unbounded, and a page past the table is not a slot.
    {
        static const int npages[5] = { 4, 4, 2, 3, 4 };
        int k = tutorial_current ? (int)(tutorial_current - tutorial_entries) : rndi(5);
        tutorial_page = rndi(npages[k]);
    }
    tutorial_was_paused = rndi(2);
    tutorial_drawn = rndi(2);
    Ignore_tutorial = rndi(5) == 0;

    // credits
    {
        int n = 0, lines = rndi(30);
        for (int i = 0; i < lines && n < 0x1f00; i++) {
            n += snprintf(credits_buf + n, 0x2000 - n, "%s%s%d", credit_prefixes[rndi(14)], rndi(5) ? "Name " : "", rndi(1000));
            credits_buf[n++] = 0;
        }
        credits_buf[n] = 0;
        credits_lines = credits_buf;
        credits_line_count = rndi(4) == 0 ? lines + rndi(3) : rndi(lines + 1);   // past the end: empty lines (the buffer ends in NULs)
        if (credits_line_count > lines)
            credits_line_count = lines;
    }
    credits_left_align = rndi(2);
    credits_scroll_y = rndi(10) == 0 ? -100.0f : (float)(rndi(200000) - 50000) / 37.0f;
    credits_saved_mempool_offset = (unsigned)rnd() & 0xfffff;
    credits_bkgrnd_bm = rndi(2800);
    set_timer(&credits_timer);

    // characters, the party, the level objects
    info_mem.name = rndi(4) == 0 ? "onif" : rndi(3) == 0 ? "OniF" : rndi(2) ? "orenian#3" : "12goblin";
    info_mem.flags = rndi(2) ? 0x200 : (unsigned)rndi(0x10000);
    info_mem.damage = (ushort)rnd();
    info_mem.species = rndi(5);
    for (int i = 0; i < 7; i++)
        info_mem.resistance.level[i] = rndi(3) ? 2 : rndi(6);
    weapon.type = &weapon_type;
    weapon_type.damage = (ushort)rnd();
    for (int i = 0; i < 3; i++) {
        Character *c = (Character *)char_mem[i];
        c->info = &info_mem;
        c->level = (short)(rndi(70) - 2);
        c->hp = rndi(10) == 0 ? -0.5f : (float)(rndi(100000)) / 77.0f;
        c->equipment[5] = rndi(3) ? &weapon : NULL;
    }
    Character *a = (Character *)char_mem[1], *b = (Character *)char_mem[2];
    if (rndi(5) == 0)
        living_list_inactive.live_next = &living_list_inactive;
    else {
        living_list_inactive.live_next = a;
        a->live_next = rndi(2) ? b : &living_list_inactive;
        b->live_next = &living_list_inactive;
    }
    Player *p0 = (Player *)player_mem[0], *p1 = (Player *)player_mem[1];
    if (rndi(5) == 0)
        party_list.next = &party_list;
    else {
        party_list.next = p0;
        p0->next = rndi(2) ? p1 : &party_list;
        p1->next = &party_list;
    }
    p0->handle = rndi(1000); p1->handle = rndi(1000);
    level_s3d.meshes = (lobj *)lobj_mem;
    for (int i = 0; i < 4; i++)
        for (int k = 0; k < (int)sizeof lobj_mem[i]; k++)
            lobj_mem[i][k] = (unsigned char)rnd();
    for (int k = 0; k < (int)sizeof door_mem; k++)
        door_mem[k] = (unsigned char)rnd();

    // The cursor near a target.
    int kind = rndi(6);
    if (kind == 0) {
        int on = rndi(19);
        game_mouse_x = journal_buttons[on].x + rndi(journal_buttons[on].w + 1);
        game_mouse_y = journal_buttons[on].y + rndi(journal_buttons[on].h + 1);
    } else if (kind == 1) {
        int on = rndi(7);
        game_mouse_x = assess_buttons[on].x + rndi(assess_buttons[on].w + 1);
        game_mouse_y = assess_buttons[on].y + rndi(assess_buttons[on].h + 1);
    } else if (kind == 2) {
        // A quest row or the description (the unit's layout: 640 / 800 / 1024).
        static const int lx[3] = { 27, 34, 43 }, ly[3] = { 95, 117, 152 };
        game_mouse_x = lx[resolution_index] + rndi(650);
        game_mouse_y = ly[resolution_index] + rndi(500);
    } else if (kind == 3) {
        game_mouse_x = journal_thumb_pos[rndi(2)][0] + rndi(40);
        game_mouse_y = journal_thumb_pos[rndi(2)][1] + rndi(300);
    } else {
        game_mouse_x = rndi(1100) - 50;
        game_mouse_y = rndi(800) - 50;
    }
    static char f828[96];
    static const char *const fmts[] = { "%s\n\nLevel: %d\nHit Points: %d/%d\nDamage: %d\nProtection: %d\nMagic Resist: %d",
                                        "%s %d %d %d %d %d %d", "%s" };
    strcpy(f828, fmts[rndi(3)]);
    localize_strings[828] = f828;
    for (int k = 400; k < 413; k++)
        localize_strings[k] = rndi(20) ? strings[k] : NULL;   // the damage type and level names may be NULL ("INVALID")
}

enum { F_COUNT = RS_SS_COUNT };
static const char *const fn_names[F_COUNT] = {
    "journal_load_bitmaps",
    "journal_init",
    "journal_update_list_scrollbar",
    "journal_select_quest",
    "journal_update_desc_scrollbar",
    "journal_leave",
    "journal_mouse_in_panel",
    "journal_frame",
    "journal_handle_click",
    "journal_get_quest",
    "journal_list_page_up",
    "journal_list_page_down",
    "journal_desc_page_up",
    "journal_desc_page_down",
    "journal_button_action",
    "journal_goto_shop_or_status",
    "journal_goto_inventory",
    "journal_list_scroll_up",
    "journal_list_scroll_down",
    "journal_desc_scroll_up",
    "journal_desc_scroll_down",
    "journal_update_buttons",
    "journal_drag_scrollbar",
    "journal_draw",
    "journal_draw_quest_list",
    "journal_draw_description",
    "journal_draw_list_scrollbar",
    "journal_draw_desc_scrollbar",
    "assess_load_bitmaps",
    "assess_init",
    "assess_format_info",
    "assess_update_scrollbar",
    "assess_leave",
    "assess_frame",
    "assess_handle_click",
    "assess_page_up",
    "assess_page_down",
    "assess_button_action",
    "assess_scroll_up",
    "assess_scroll_down",
    "assess_update_buttons",
    "assess_drag_scrollbar",
    "assess_draw",
    "assess_draw_text",
    "assess_draw_scrollbar",
    "assess_mouse_in_panel",
    "cmd_Ignore_tutorial",
    "tutorial_cond_basic_controls",
    "tutorial_cond_combat_part1",
    "tutorial_cond_combat_part2",
    "tutorial_cond_sewer_flece",
    "tutorial_cond_ring",
    "tutorial_reset",
    "tutorial_show",
    "tutorial_close",
    "tutorial_layout",
    "tutorial_ok_hit_test",
    "tutorial_frame",
    "tutorial_draw",
    "tutorial_is_active",
    "tutorial_mouse_in_panel",
    "credits_init",
    "credits_exit",
    "credits_get_line_size",
    "credits_leave",
    "credits_mouse_in_panel",
    "credits_frame",
    "credits_finish",
    "credits_draw",
    "credits_draw_lines",
};

// One side of a call: returns the function's int result (0 for void); out-arguments land in o[].
static long long o[40];
static char line_arg[64];
static long long run(int f, bool rust, int a, int b, void *pa)
{
#define V(id, name, ...) case id: rust ? rs_side_screens_##name(__VA_ARGS__) : cpp_##name(__VA_ARGS__); return 0;
#define RT(id, name, ...) case id: return rust ? rs_side_screens_##name(__VA_ARGS__) : cpp_##name(__VA_ARGS__);
    switch (f) {
    V(RS_SS_JOURNAL_LOAD_BITMAPS, journal_load_bitmaps)
    V(RS_SS_JOURNAL_INIT, journal_init)
    V(RS_SS_JOURNAL_UPDATE_LIST_SCROLLBAR, journal_update_list_scrollbar, a)
    V(RS_SS_JOURNAL_UPDATE_DESC_SCROLLBAR, journal_update_desc_scrollbar)
    V(RS_SS_JOURNAL_LEAVE, journal_leave)
    RT(RS_SS_JOURNAL_MOUSE_IN_PANEL, journal_mouse_in_panel, a, b)
    RT(RS_SS_JOURNAL_FRAME, journal_frame, a)
    RT(RS_SS_JOURNAL_HANDLE_CLICK, journal_handle_click, a)
    V(RS_SS_JOURNAL_LIST_PAGE_UP, journal_list_page_up, a)
    V(RS_SS_JOURNAL_LIST_PAGE_DOWN, journal_list_page_down, a)
    V(RS_SS_JOURNAL_DESC_PAGE_UP, journal_desc_page_up)
    V(RS_SS_JOURNAL_DESC_PAGE_DOWN, journal_desc_page_down)
    V(RS_SS_JOURNAL_BUTTON_ACTION, journal_button_action, a)
    V(RS_SS_JOURNAL_GOTO_SHOP_OR_STATUS, journal_goto_shop_or_status)
    V(RS_SS_JOURNAL_GOTO_INVENTORY, journal_goto_inventory)
    V(RS_SS_JOURNAL_LIST_SCROLL_UP, journal_list_scroll_up, a)
    V(RS_SS_JOURNAL_LIST_SCROLL_DOWN, journal_list_scroll_down, a)
    V(RS_SS_JOURNAL_DESC_SCROLL_UP, journal_desc_scroll_up)
    V(RS_SS_JOURNAL_DESC_SCROLL_DOWN, journal_desc_scroll_down)
    V(RS_SS_JOURNAL_UPDATE_BUTTONS, journal_update_buttons)
    V(RS_SS_JOURNAL_DRAG_SCROLLBAR, journal_drag_scrollbar)
    V(RS_SS_JOURNAL_DRAW, journal_draw)
    V(RS_SS_JOURNAL_DRAW_QUEST_LIST, journal_draw_quest_list)
    V(RS_SS_JOURNAL_DRAW_DESCRIPTION, journal_draw_description)
    V(RS_SS_JOURNAL_DRAW_LIST_SCROLLBAR, journal_draw_list_scrollbar, a)
    V(RS_SS_JOURNAL_DRAW_DESC_SCROLLBAR, journal_draw_desc_scrollbar)
    V(RS_SS_ASSESS_LOAD_BITMAPS, assess_load_bitmaps)
    V(RS_SS_ASSESS_UPDATE_SCROLLBAR, assess_update_scrollbar)
    V(RS_SS_ASSESS_LEAVE, assess_leave)
    RT(RS_SS_ASSESS_FRAME, assess_frame, a)
    RT(RS_SS_ASSESS_HANDLE_CLICK, assess_handle_click, a)
    V(RS_SS_ASSESS_PAGE_UP, assess_page_up)
    V(RS_SS_ASSESS_PAGE_DOWN, assess_page_down)
    V(RS_SS_ASSESS_BUTTON_ACTION, assess_button_action, a)
    V(RS_SS_ASSESS_SCROLL_UP, assess_scroll_up)
    V(RS_SS_ASSESS_SCROLL_DOWN, assess_scroll_down)
    V(RS_SS_ASSESS_UPDATE_BUTTONS, assess_update_buttons)
    V(RS_SS_ASSESS_DRAG_SCROLLBAR, assess_drag_scrollbar)
    V(RS_SS_ASSESS_DRAW, assess_draw)
    V(RS_SS_ASSESS_DRAW_TEXT, assess_draw_text)
    V(RS_SS_ASSESS_DRAW_SCROLLBAR, assess_draw_scrollbar)
    RT(RS_SS_ASSESS_MOUSE_IN_PANEL, assess_mouse_in_panel, a, b)
    V(RS_SS_CMD_IGNORE_TUTORIAL, cmd_Ignore_tutorial)
    RT(RS_SS_TUTORIAL_COND_BASIC_CONTROLS, tutorial_cond_basic_controls)
    RT(RS_SS_TUTORIAL_COND_COMBAT_PART1, tutorial_cond_combat_part1)
    RT(RS_SS_TUTORIAL_COND_COMBAT_PART2, tutorial_cond_combat_part2)
    RT(RS_SS_TUTORIAL_COND_SEWER_FLECE, tutorial_cond_sewer_flece)
    RT(RS_SS_TUTORIAL_COND_RING, tutorial_cond_ring)
    V(RS_SS_TUTORIAL_RESET, tutorial_reset)
    V(RS_SS_TUTORIAL_SHOW, tutorial_show, a)
    V(RS_SS_TUTORIAL_CLOSE, tutorial_close)
    RT(RS_SS_TUTORIAL_OK_HIT_TEST, tutorial_ok_hit_test)
    RT(RS_SS_TUTORIAL_FRAME, tutorial_frame, a)
    V(RS_SS_TUTORIAL_DRAW, tutorial_draw)
    RT(RS_SS_TUTORIAL_IS_ACTIVE, tutorial_is_active)
    RT(RS_SS_TUTORIAL_MOUSE_IN_PANEL, tutorial_mouse_in_panel, a, b)
    V(RS_SS_CREDITS_INIT, credits_init)
    V(RS_SS_CREDITS_EXIT, credits_exit)
    V(RS_SS_CREDITS_LEAVE, credits_leave)
    RT(RS_SS_CREDITS_MOUSE_IN_PANEL, credits_mouse_in_panel, a, b)
    RT(RS_SS_CREDITS_FRAME, credits_frame, a)
    V(RS_SS_CREDITS_FINISH, credits_finish)
    V(RS_SS_CREDITS_DRAW, credits_draw)
    case RS_SS_JOURNAL_SELECT_QUEST:
        rust ? rs_side_screens_journal_select_quest(pa) : cpp_journal_select_quest((quest_info *)pa);
        return 0;
    case RS_SS_JOURNAL_GET_QUEST:
        return (long long)ptr_id(rust ? rs_side_screens_journal_get_quest(a, b) : (void *)cpp_journal_get_quest(a, b));
    case RS_SS_ASSESS_INIT:
        rust ? rs_side_screens_assess_init(pa) : cpp_assess_init((Character *)pa);
        return 0;
    case RS_SS_ASSESS_FORMAT_INFO:
        rust ? rs_side_screens_assess_format_info(pa) : cpp_assess_format_info((Character *)pa);
        return 0;
    case RS_SS_TUTORIAL_LAYOUT: {
        int v[4] = { 7, 7, 7, 7 }, offs[20], lens[20];
        memset(offs, 0, sizeof offs);
        memset(lens, 0, sizeof lens);
        rust ? rs_side_screens_tutorial_layout(&v[0], &v[1], &v[2], &v[3], offs, lens)
             : cpp_tutorial_layout(&v[0], &v[1], &v[2], &v[3], offs, lens);
        for (int i = 0; i < 4; i++) o[i] = v[i];
        for (int i = 0; i < 16; i++) { o[4 + i] = offs[i]; o[20 + i] = lens[i]; }
        return 0;
    }
    case RS_SS_CREDITS_GET_LINE_SIZE: {
        int w = 5, h = 6;
        rust ? rs_side_screens_credits_get_line_size(&w, &h, line_arg) : cpp_credits_get_line_size(&w, &h, line_arg);
        o[0] = w; o[1] = h;
        return 0;
    }
    case RS_SS_CREDITS_DRAW_LINES:
        return rust ? rs_side_screens_credits_draw_lines(a, b, line_arg) : cpp_credits_draw_lines(a, b, line_arg);
    }
#undef V
#undef RT
    return 0;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    for (int i = 0; i < 1000; i++) {
        snprintf(strings[i], sizeof strings[i], "str%d", i);
        if (i != 828)
            localize_strings[i] = strings[i];
    }
    for (int i = 0; i < 7; i++)
        damage_type_loc_names[i] = &localize_strings[400 + i];
    for (int i = 0; i < 6; i++)
        resistance_level_names[i] = &localize_strings[407 + i];
    for (int i = 0; i < MAX_QUESTS; i++)
        snprintf(quest_names[i], sizeof quest_names[i], "quest%d", i);
    for (int i = 0; i < 12; i++)
        snprintf(step_texts[i], sizeof step_texts[i], "Step %d text: go there, find it, bring it back to %d.", i, i * 7);
    // Long tutorial pages (the slots the page tables reference: 913..931).
    static char pages[32][200];
    for (int i = 913; i <= 931; i++) {
        snprintf(pages[i - 913], sizeof pages[0], "Tutorial page %d. Lorem ipsum dolor sit amet, a longer text that the box wraps"
                 " over several lines, %d.", i, i * 3);
        localize_strings[i] = pages[i - 913];
    }
    memcpy(entries0, tutorial_entries, sizeof entries0);

    size_t ws = world_size();
    unsigned char *w0 = (unsigned char *)malloc(ws), *wc = (unsigned char *)malloc(ws), *wr = (unsigned char *)malloc(ws);
    static log_t log_c, log_r;
    long calls[F_COUNT] = { 0 }, diffs[F_COUNT] = { 0 };
    long total = 0;
    rng = seed * 0x2545f4914f6cdd1dull + 1;
    for (long c = 0; c < cases; c++) {
        int f = (int)(c % F_COUNT);
        random_world();
        int a, b = rndi(1000) - 100;
        void *pa = NULL;
        switch (f) {
        case RS_SS_JOURNAL_FRAME: case RS_SS_JOURNAL_HANDLE_CLICK: case RS_SS_ASSESS_FRAME: case RS_SS_ASSESS_HANDLE_CLICK:
        case RS_SS_TUTORIAL_FRAME: case RS_SS_CREDITS_FRAME:
            a = keys[rndi((int)(sizeof keys / sizeof keys[0]))];
            break;
        case RS_SS_JOURNAL_UPDATE_LIST_SCROLLBAR: case RS_SS_JOURNAL_LIST_PAGE_UP: case RS_SS_JOURNAL_LIST_PAGE_DOWN:
        case RS_SS_JOURNAL_LIST_SCROLL_UP: case RS_SS_JOURNAL_LIST_SCROLL_DOWN: case RS_SS_JOURNAL_DRAW_LIST_SCROLLBAR:
            a = rndi(3) - 1;
            break;
        case RS_SS_JOURNAL_GET_QUEST:
            a = rndi(4) - 1;
            b = rndi(25) - 2;
            break;
        case RS_SS_JOURNAL_BUTTON_ACTION:
            a = rndi(22) - 2;
            break;
        case RS_SS_ASSESS_BUTTON_ACTION:
            a = rndi(10) - 2;
            break;
        case RS_SS_TUTORIAL_SHOW:
            a = rndi(9) - 2;
            break;
        case RS_SS_CREDITS_DRAW_LINES:
            a = rndi(1000) - 20;
            b = rndi(800) - 60;
            break;
        default:
            a = rndi(1100) - 50;
            break;
        }
        if (f == RS_SS_JOURNAL_SELECT_QUEST)
            pa = random_quest();
        if (f == RS_SS_ASSESS_INIT || f == RS_SS_ASSESS_FORMAT_INFO)
            pa = char_mem[rndi(3)];
        if (f == RS_SS_JOURNAL_DRAG_SCROLLBAR || (f == RS_SS_JOURNAL_FRAME && journal_mouse_mode == 2))
            if (journal_drag_scrollbar_index == -1)
                journal_drag_scrollbar_index = rndi(2);   // mode 2 is entered with 0, 1 or 3 only
        snprintf(line_arg, sizeof line_arg, "%s%s%d", credit_prefixes[rndi(14)], rndi(4) ? "Line " : "", rndi(100));
        world_get(w0);
        case_seed = rnd();
        memset(o, 0, sizeof o);

        cur_log = &log_c; log_c.n = 0; call_no = 0;
        long long vc = run(f, false, a, b, pa);
        world_get(wc);
        long long oc[40];
        memcpy(oc, o, sizeof o);

        world_set(w0);
        memset(o, 0, sizeof o);
        cur_log = &log_r; log_r.n = 0; call_no = 0;
        long long vr = run(f, true, a, b, pa);
        world_get(wr);

        calls[f]++;
        bool same_log = log_c.n == log_r.n && !memcmp(log_c.v, log_r.v, sizeof(uint64_t) * log_c.n);
        bool same_world = !memcmp(wc, wr, ws);
        bool same_out = !memcmp(oc, o, sizeof o);
        if (vc != vr || !same_log || !same_world || !same_out) {
            if (diffs[f] < 3) {
                int at = 0;
                while (at < log_c.n && at < log_r.n && log_c.v[at] == log_r.v[at])
                    at++;
                printf("  differs: %s case %ld (a %d, b %d): result %lld / %lld, log %d / %d (first at %d: %llx / %llx), world %s, out %s\n",
                       fn_names[f], c, a, b, vc, vr, log_c.n, log_r.n, at, at < log_c.n ? (unsigned long long)log_c.v[at] : 0ull,
                       at < log_r.n ? (unsigned long long)log_r.v[at] : 0ull, same_world ? "same" : "differs",
                       same_out ? "same" : "differs");
                if (!same_world) {
                    size_t off = 0;
                    while (off < ws && wc[off] == wr[off])
                        off++;
                    size_t base = 0;
                    for (auto &r : ranges) {
                        if (off < base + r.n) {
                            printf("    world range %d +%zu: %02x / %02x\n", (int)(&r - ranges), off - base, wc[off], wr[off]);
                            break;
                        }
                        base += r.n;
                    }
                }
            }
            diffs[f]++;
            total++;
        }
    }
    printf("side_screens difftest: %ld cases, seed %llu\n", cases, (unsigned long long)seed);
    for (int f = 0; f < F_COUNT; f++)
        printf("  %-38s %8ld calls %8ld differences\n", fn_names[f], calls[f], diffs[f]);
    printf("side_screens difftest total: %ld differences\n", total);
    return total ? 1 : 0;
}
