// The differential test of the Rust port's ui_core module (2026-12-17, round 8; src/rust/notes/ui_core.md): the 71
// ported functions of game/unnamed_interface_0x411270.cpp and game/unnamed_icam_0x410760.cpp on random states, the C++
// reference body (cpp_<name>, the units compiled with RUST_UI_CORE) against the Rust export (rs_ui_core_<name>), with
// stand-ins for every game function the units and the glue's shims call. Each stand-in logs its call (an id from its
// name and its arguments: numbers, float bits, the contents of the strings, a colour by identity and bytes, the object a
// pointer names) and answers from a hash of the case seed and the call's position in the log, so two sides that make
// the same calls in the same order get the same answers and any other order shows. After each side the log, the result
// and the world (the units' state, the fake characters, players, lights and instances, the light and camera globals,
// the out-arguments) are kept; the world is written back before the other side runs. Built and run by
// tools/rust-ui_core-difftest.mjs (linked at 0x400000, not large-address aware, as the game: the PTR32 fields and the
// choice popup's int-cast pointers need addresses below 2 GB). Not original code; no game files.
//
//   ui_core-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include "vsdk/gr/gr.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/console.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/geom/effect_mem.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "engine/gamesound/gamesound.h"
#include "engine/camera/camera.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/rendering/levelrender.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "levelscripts/level_scripts.h"
#include "summoner/interface/new_assess.h"
#include "summoner/interface/new_automap.h"
#include "summoner/interface/new_buysell.h"
#include "summoner/interface/new_charselect.h"
#include "summoner/interface/new_credits.h"
#include "summoner/interface/new_dialogue.h"
#include "summoner/interface/new_gamecreate.h"
#include "summoner/interface/new_gamelist.h"
#include "summoner/interface/new_help.h"
#include "summoner/interface/new_hud.h"
#include "summoner/interface/new_inventory.h"
#include "summoner/interface/new_itemtrade.h"
#include "summoner/interface/new_journal.h"
#include "summoner/interface/new_levelselect.h"
#include "summoner/interface/new_mainmenu.h"
#include "summoner/interface/new_multi.h"
#include "summoner/interface/new_options.h"
#include "summoner/interface/new_pickup.h"
#include "summoner/interface/new_playmenu.h"
#include "summoner/interface/new_pxochat.h"
#include "summoner/interface/new_saveload.h"
#include "summoner/interface/new_skill.h"
#include "summoner/interface/new_spell.h"
#include "summoner/interface/new_status.h"
#include "summoner/interface/new_tutorial.h"
#include "experimental/experimental.h"
#include "experimental/ui_shift.h"
#include "engine/rust/ui_core_rust.h"

// ---- The units' data (defined by the units) ----------------------------------------------------------------------------

struct ui_message_box_state {
    char  title[0x21];
    char  text[0x100];
    int   x, y, button_count;
    char  button_labels[3][32];
    int   hover_button;
};
struct ui_choice_popup_state {
    char  title[0x201];
    int   x, y, w, h, count;
    char *choices[16];
    int  *values;
    bool *enabled;
    int   hover;
};
extern ui_message_box_state ui_message_box;
extern ui_choice_popup_state ui_choice_popup;
extern int   ui_tooltip_rect_x, ui_tooltip_rect_y, ui_tooltip_rect_w, ui_tooltip_rect_h;
extern int   ui_tooltip_x, ui_tooltip_y, ui_tooltip_text_w, ui_tooltip_text_h;
extern char  ui_tooltip_text[64];
extern void (*ui_message_box_callback)(int);
extern bool  ui_message_box_paused;
extern float ui_3d_saved_ambient_r, ui_3d_saved_ambient_g, ui_3d_saved_ambient_b;
extern int   ui_3d_saved_max_lights, ui_3d_lights[10], ui_3d_light_count;
extern int   cutscene_loading_total, cutscene_loading_progress;
extern float leader_marker_phase;
extern int   ui_tooltip_offset_y[3];
extern int   ui_tooltip_pad_left, ui_tooltip_pad_right, ui_tooltip_pad_top, ui_tooltip_pad_bottom;

// Other units' data the units read (defined here).
int game_flags;
int game_mouse_x, game_mouse_y;
int resolution_index;
int cur_level_index;
float reported_frametime;
gr::Mode gr_string_mode(3, 2, 3, 3, 0, 3);
gr::Mode gr_rect_mode(1, 2, 3, 3, 0, 3);
gr::Mode gr_line_mode(2, 2, 3, 3, 0, 3);
gr::Mode gr_bitmap_wrap_mode(1, 1, 3, 3, 0, 3);
bool itemtrade_gold_input_active;
float light_ambient_r, light_ambient_g, light_ambient_b;
int lights_max_per_object;
int calling_a_command_function, checking_status_for_command, doing_help_for_comand;
Player *party_leader;
Character *cur_character;
Character *cur_summon;
mp_player *mp_local_player;
SummonerOptions Summoner_options;

// ---- The call log and the answers ----------------------------------------------------------------------------------

static uint64_t case_seed;
static int call_no;
static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
static uint64_t ans(uint64_t id) { return mix(case_seed * 0x9e3779b97f4a7c15ull + (uint64_t)call_no * 1000003u + id); }
static int ans_int(uint64_t id, int n) { return (int)(ans(id) % (uint64_t)n); }
static bool ans_bool(uint64_t id, int pct) { return (int)(ans(id) % 100) < pct; }

#define LOG_MAX 4096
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
static constexpr uint64_t H(const char *s, uint64_t h = 1469598103934665603ull)
{
    return *s ? H(s + 1, (h ^ (unsigned char)*s) * 1099511628211ull) : h;
}
#define CALL(name) (lg(H(name)), call_no++, H(name))

// ---- The fake world ----------------------------------------------------------------------------------------------------

enum { NCHAR = 6, NPLAYER = 5, NLIGHT = 6 };
alignas(16) static unsigned char char_mem[NCHAR][sizeof(Character)];
alignas(16) static unsigned char player_mem[NPLAYER][sizeof(Player)];
alignas(16) static unsigned char info_mem[2][sizeof(char_info)];
alignas(16) static unsigned char item_mem[2][sizeof(item_info)];
alignas(16) static unsigned char itype_mem[2][sizeof(ItemType)];
alignas(16) static unsigned char ci_mem[3][sizeof(character_instance)];
alignas(16) static unsigned char cac_mem[sizeof(ca_character)];
alignas(16) static unsigned char mesh_mem[sizeof(ca_mesh)];
alignas(16) static unsigned char vim_mem[sizeof(ca_vim)];
alignas(16) static unsigned char vfx_mem[2][sizeof(vfx_instance)];
alignas(16) static unsigned char light_mem[NLIGHT][sizeof(vfx_light_desc)];
alignas(16) static unsigned char base_mem[sizeof(vfx_base)];
alignas(16) static char track_mem[0x70 * 16];
alignas(16) static unsigned char mpp_mem[sizeof(mp_player)];
alignas(16) static unsigned char cutscene_mem[64];
static Character *chars[NCHAR];
static Player *players[NPLAYER];
static int party_count;   // players[0..party_count) are in the party circle
static int multi_textures[6];
alignas(16) static unsigned char icam_mem[0x3628];
static matrix out_orient;
static vector3 out_pos;
static float out_f[4];
alignas(16) static unsigned char setscreen_arg[16];
static int popup_values[16];
static bool popup_enabled[16];
static char strpool[24][80];
static char *popup_items[16];
static char longtext[320];

static uint64_t oid(const void *p)
{
    if (!p)
        return 0;
    for (int i = 0; i < NCHAR; i++)
        if (p == char_mem[i]) return 0x100 + i;
    for (int i = 0; i < NPLAYER; i++)
        if (p == player_mem[i]) return 0x200 + i;
    if (p == &living_list) return 0x300;
    if (p == &party_list) return 0x301;
    for (int i = 0; i < 3; i++)
        if (p == ci_mem[i]) return 0x400 + i;
    if (p == &ui_character_instance) return 0x410;
    for (int i = 0; i < 2; i++)
        if (p == vfx_mem[i]) return 0x500 + i;
    for (int i = 0; i < NLIGHT; i++)
        if (p == light_mem[i]) return 0x600 + i;
    for (int i = 0; i < 2; i++)
        if (p == info_mem[i]) return 0x700 + i;
    if (p == base_mem) return 0x800;
    if (p == cutscene_mem) return 0x900;
    return 0xbad0000 | ((uintptr_t)p & 0xffff);
}
static uint64_t colour_id(const Color *c)
{
    static const Color *const known[] = { &ui_color_text, &ui_color_highlight, &ui_color_disabled, &ui_color_white,
        &ui_color_chain_message, &ui_color_red, &ui_color_text_box_bg, &ui_color_panel_shadow, &ui_color_panel_frame,
        &ui_color_panel_inner, &ui_color_loading_bar };
    uint32_t bytes;
    memcpy(&bytes, c, 4);
    for (unsigned i = 0; i < sizeof known / sizeof known[0]; i++)
        if (c == known[i])
            return ((uint64_t)(i + 1) << 32) | bytes;
    return (0xffull << 32) | bytes;   // a local copy (the faded HUD message colours)
}

// ---- The stand-ins: the classes the units use --------------------------------------------------------------------------

Color::Color(int r_, int g_, int b_, int a_) { r = (ubyte)r_; g = (ubyte)g_; b = (ubyte)b_; a = (ubyte)a_; }
GameTimer::GameTimer() { value = -1; }
RealtimeTimer::RealtimeTimer() { value = -1; }
static uint64_t tid(const void *t)
{
    return t == &hud_message_timer ? 1 : t == &hud_chain_message_timer ? 2 : t == &interface_input_delay_timer ? 3 : 0xbad;
}
bool GameTimer::elapsed() { uint64_t h = CALL("GameTimer::elapsed"); lg(tid(this)); lg(value); return ans_bool(h, 30); }
void GameTimer::invalidate() { CALL("GameTimer::invalidate"); lg(tid(this)); value = -1; }
bool GameTimer::valid() { CALL("GameTimer::valid"); lg(tid(this)); lg(value); return value >= 0; }
int GameTimer::GetRemainingTime() { uint64_t h = CALL("GameTimer::GetRemainingTime"); lg(tid(this)); return ans_int(h, 5000) - 500; }
void GameTimer::SetTimeout(int ms) { CALL("GameTimer::SetTimeout"); lg(tid(this)); lg(ms); value = ms + 77; }
void RealtimeTimer::SetTimeout(int ms) { CALL("RealtimeTimer::SetTimeout"); lg(tid(this)); lg(ms); value = ms + 99; }
bool RealtimeTimer::elapsed() { uint64_t h = CALL("RealtimeTimer::elapsed"); lg(tid(this)); lg(value); return ans_bool(h, 60); }

void matrix::set_from_angles(float p, float b, float h)
{
    CALL("matrix::set_from_angles"); lg(fb(p)); lg(fb(b)); lg(fb(h));
    float m[9] = { p, b, h, p + b, b * 2.0f, h - p, 1.0f, p * h, b - h };
    memcpy(this, m, sizeof m);
}
matrix matrix::operator*(const matrix &o) const
{
    float a[9], b[9], r[9];
    memcpy(a, this, sizeof a);
    memcpy(b, &o, sizeof b);
    CALL("matrix::operator*");
    for (int i = 0; i < 9; i++) {
        lg(fb(a[i])); lg(fb(b[i]));
        r[i] = a[i] * 0.5f + b[(i + 3) % 9];
    }
    matrix m;
    memcpy(&m, r, sizeof r);
    return m;
}

int Character::is_main_hero() { uint64_t h = CALL("Character::is_main_hero"); lg(oid(this)); return ans_bool(h, 50); }
void Character::update_locomotion_anim() { CALL("Character::update_locomotion_anim"); lg(oid(this)); }
void character_instance::clear_action_anims() { CALL("ci::clear_action_anims"); lg(oid(this)); }
void character_instance::clear_state_anims() { CALL("ci::clear_state_anims"); lg(oid(this)); }
void character_instance::set_state_weight(int anim, float w) { CALL("ci::set_state_weight"); lg(oid(this)); lg(anim); lg(fb(w)); }
void character_instance::process(float t, bool culled, int lod) { CALL("ci::process"); lg(oid(this)); lg(fb(t)); lg(culled); lg(lod); }
void vfx_light_desc::sample(void *track, float t)
{
    uint64_t h = CALL("vfx_light_desc::sample");
    lg(oid(this)); lg((uint64_t)((char *)track - track_mem)); lg(fb(t));
    pos.x += 1.0f;   // the sample moves the light: the position must be read before it
    range = (short)(ans_int(h, 0x8000) - 0x2000);
    r = (ubyte)ans_int(h + 1, 256);
    g = (ubyte)ans_int(h + 2, 256);
    b = (ubyte)ans_int(h + 3, 256);
}

// ---- The stand-ins: free functions ------------------------------------------------------------------------------------

void empty_function() {}   // the folded empty set-up functions: the Rust does not call them (no log)

#define V0(name) void name() { CALL(#name); }
#define I1(name, n) int name(int a) { uint64_t h = CALL(#name); lg(a); return ans_int(h, n) - 1; }
#define B2(name) bool name(int x, int y) { uint64_t h = CALL(#name); lg(x); lg(y); return ans_bool(h, 50); }
#define I0(name, n) int name() { uint64_t h = CALL(#name); return ans_int(h, n); }

void gr_set_color(int r, int g, int b, int a) { CALL("gr_set_color"); lg(r); lg(g); lg(b); lg(a); }
void gr_set_color_ptr(Color *c) { CALL("gr_set_color_ptr"); lg(colour_id(c)); }
void ui_gr_rect(int x, int y, int w, int h, gr::Mode mode, float z)
{
    CALL("ui_gr_rect"); lg(x); lg(y); lg(w); lg(h); lg(mb(mode)); lg(fb(z));
}
void ui_gr_line(float x1, float y1, float x2, float y2, gr::Mode mode)
{
    CALL("ui_gr_line"); lg(fb(x1)); lg(fb(y1)); lg(fb(x2)); lg(fb(y2)); lg(mb(mode));
}
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode mode)
{
    CALL("ui_gr_string"); lg(x); lg(y); lg(sh(s)); lg(font); lg(mb(mode));
}
void ui_gr_get_clip(int *x, int *y, int *w, int *h)
{
    uint64_t k = CALL("ui_gr_get_clip");
    *x = ans_int(k, 100); *y = ans_int(k + 1, 100); *w = ans_int(k + 2, 1600); *h = ans_int(k + 3, 1200);
}
namespace gr {
void ui_set_clip(int x, int y, int w, int h) { CALL("gr::ui_set_clip"); lg(x); lg(y); lg(w); lg(h); }
#undef set_clip
void set_clip(int x, int y, int w, int h) { CALL("gr::set_clip"); lg(x); lg(y); lg(w); lg(h); }
void reset_clip() { CALL("gr::reset_clip"); }
}
int ui_gr_screen_width() { uint64_t h = CALL("ui_gr_screen_width"); return 640 + ans_int(h, 1300); }
int ui_gr_screen_height() { uint64_t h = CALL("ui_gr_screen_height"); return 480 + ans_int(h, 900); }
static bool fixed_metrics;   // fixed font metrics (60 x 12), so a test can put the mouse on a message box button's edge
void gr_get_string_size(int *w, int *h, const char *s, int len, int font)
{
    uint64_t k = CALL("gr_get_string_size"); lg(sh(s)); lg(len); lg(font);
    if (fixed_metrics) {
        *w = 60;
        *h = 12;
        return;
    }
    *w = ans_int(k, 3) == 0 ? 0 : ans_int(k + 1, 400);
    *h = ans_int(k + 2, 30);
}
int gr_get_font_height(int font) { uint64_t h = CALL("gr_get_font_height"); lg(font); return fixed_metrics ? 12 : 1 + ans_int(h, 30); }
int gr_split_str(int *len, int *off, const char *s, int max_w, int max_lines, char ignore, int font)
{
    uint64_t h = CALL("gr_split_str"); lg(sh(s)); lg(max_w); lg(max_lines); lg(ignore); lg(font);
    int n = (int)strlen(s), lines = ans_int(h, max_lines + 1), at = 0;
    for (int i = 0; i < lines; i++) {
        int l = ans_int(h + 10 + i, 64);   // at most 63 bytes: a longer line overflows the C++'s 64-byte stack buffer (notes)
        if (at + l > n)
            l = n - at;
        off[i] = at;
        len[i] = l;
        at += l;
    }
    return lines;
}
void ui_gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh_, gr::Mode mode)
{
    CALL("ui_gr_bitmap_stretched"); lg(bm); lg(x); lg(y); lg(w); lg(h); lg(sx); lg(sy); lg(sw); lg(sh_); lg(mb(mode));
}
void bm_get_dimensions(int bm, int *w, int *h)
{
    uint64_t k = CALL("bm_get_dimensions"); lg(bm);
    *w = ans_int(k, 2048);
    *h = ans_int(k + 1, 2048);
}
int bm_load(const char *name, int path, int unk) { uint64_t h = CALL("bm_load"); lg(sh(name)); lg(path); lg(unk); return ans_int(h, 3000) - 1; }
V0(gr_clear)
V0(gr_flip)
void gr_setup_3d(matrix *orient, vector3 *pos, float fov, bool zbuffer, int a5)
{
    CALL("gr_setup_3d"); lg(orient == &camera_view_orient); lg(pos == &camera_view_pos); lg(fb(fov)); lg(zbuffer); lg(a5);
}
void gr_get_view_fov(float *h_fov, float *v_fov)
{
    uint64_t k = CALL("gr_get_view_fov");
    lg(v_fov == &interface_view_fov);
    *h_fov = (float)ans_int(k, 1000) * 0.1f;
    *v_fov = (float)ans_int(k + 1, 1000) * 0.1f;
}
float gr_fov_to_vertical(float fov) { uint64_t h = CALL("gr_fov_to_vertical"); lg(fb(fov)); return fov * 0.75f + (float)ans_int(h, 7); }
void place_ground_decal(int bm, vector3 *pos, float yaw, float w, float h)
{
    CALL("place_ground_decal"); lg(bm); lg(fb(pos->x)); lg(fb(pos->y)); lg(fb(pos->z)); lg(fb(yaw)); lg(fb(w)); lg(fb(h));
}
I0(exp_ws_view_width, 2000)
I0(exp_ws_view_height, 1500)
int exp_ws_panel_width(int width) { uint64_t h = CALL("exp_ws_panel_width"); lg(width); return width + ans_int(h, 200); }
I0(exp_ws_real_screen_height, 1500)
int exp_ws_side_panel_begin(bool frame) { uint64_t h = CALL("exp_ws_side_panel_begin"); lg(frame); return ans_int(h, 5); }
void exp_ws_side_panel_end(int undo) { CALL("exp_ws_side_panel_end"); lg(undo); }
I0(automap_get_panel_width, 600)
I0(spells_get_panel_width, 600)
I0(skills_get_panel_width, 600)
I0(itemtrade_get_panel_width, 600)
I0(hud_get_panel_height, 300)
void mouse_get_delta(int *dx, int *dy, int *dz)
{
    uint64_t h = CALL("mouse_get_delta");
    *dx = ans_bool(h, 60) ? 0 : ans_int(h + 1, 7) - 3;
    *dy = ans_bool(h + 2, 60) ? 0 : ans_int(h + 3, 7) - 3;
    *dz = ans_bool(h + 4, 70) ? 0 : ans_int(h + 5, 5) - 2;
}
bool mouse_is_down(int b) { uint64_t h = CALL("mouse_is_down"); lg(b); return ans_bool(h, 40); }
bool mouse_was_pressed(int b) { uint64_t h = CALL("mouse_was_pressed"); lg(b); return ans_bool(h, 30); }
V0(mouse_flush)
int game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    uint64_t h = CALL("game_play_sound"); lg(handle); lg(fb(volume)); lg(fb(pan)); lg(unused); lg(group);
    return ans_int(h, 100);
}
void game_pause(int a, int b) { CALL("game_pause"); lg(a); lg(b); }
V0(game_unpause)
bool game_is_paused() { uint64_t h = CALL("game_is_paused"); return ans_bool(h, 50); }
int gameseq_get_state() { uint64_t h = CALL("gameseq_get_state"); return ans_bool(h, 60) ? 4 : ans_int(h + 1, 8); }
V0(ui_screen_stop_player)
void hud_drag_icon_begin(int x, int y, int w, int h, int kind, int id)
{
    CALL("hud_drag_icon_begin"); lg(x); lg(y); lg(w); lg(h); lg(kind); lg(id);
}
V0(hud_drag_icon_draw)
V0(cutscene_cleanup)
bool tutorial_is_active() { uint64_t h = CALL("tutorial_is_active"); return ans_bool(h, 30); }
B2(tutorial_mouse_in_panel)
B2(hud_mouse_in_panel)
void print_to_console(const char *s, int flags) { CALL("print_to_console"); lg(sh(s)); lg(flags); }
V0(party_inventory_clear)
I1(worldmap_frame, 300)
V0(worldmap_draw_locations)
V0(elevator_popup_frame)
I1(chat_input_frame, 300)
V0(chat_draw)
I1(hud_frame, 300)
V0(hud_draw)
V0(overhead_label_slots_clear)
// The screens.
I1(inventory_frame, 300) I1(status_frame, 300) I1(automap_frame, 300) I1(pickup_frame, 300) I1(spells_frame, 300)
I1(skills_frame, 300) I1(buysell_frame, 300) I1(saveload_frame, 300) I1(playmenu_frame, 300) I1(journal_frame, 300)
I1(pxochat_frame, 300) I1(options_frame, 300) I1(dialogue_frame, 300) I1(mainmenu_frame, 300) I1(gamelist_frame, 300)
I1(mp_charselect_frame, 300) I1(gamecreate_frame, 300) I1(mp_levelselect_frame, 300) I1(itemtrade_frame, 300)
I1(assess_frame, 300) I1(credits_frame, 300) I1(help_frame, 300)
V0(inventory_draw) V0(status_draw) V0(automap_draw) V0(pickup_draw) V0(spells_draw) V0(skills_draw) V0(buysell_draw)
V0(saveload_draw) V0(playmenu_draw) V0(journal_draw) V0(pxochat_draw) V0(options_draw) V0(dialogue_draw)
V0(mainmenu_draw) V0(gamelist_draw) V0(mp_charselect_draw) V0(gamecreate_draw) V0(mp_levelselect_draw)
V0(itemtrade_draw) V0(assess_draw) V0(credits_draw) V0(help_draw)
B2(inventory_mouse_in_panel) B2(status_mouse_in_panel) B2(automap_mouse_in_panel) B2(pickup_mouse_in_panel)
B2(spells_mouse_in_panel) B2(skills_mouse_in_panel) B2(ui_return_true) B2(saveload_mouse_in_panel)
B2(playmenu_mouse_in_panel) B2(journal_mouse_in_panel) B2(pxochat_mouse_in_panel) B2(options_mouse_in_panel)
B2(dialogue_mouse_in_panel) B2(mainmenu_mouse_in_panel) B2(gamelist_mouse_in_panel) B2(charselect_mouse_in_panel)
B2(gamecreate_mouse_in_panel) B2(levelselect_mouse_in_panel) B2(itemtrade_mouse_in_panel) B2(assess_mouse_in_panel)
B2(credits_mouse_in_panel) B2(help_mouse_in_panel)
V0(hud_leave) V0(inventory_leave) V0(status_leave) V0(automap_leave) V0(pickup_leave) V0(spells_leave)
V0(skills_leave) V0(buysell_leave) V0(saveload_leave) V0(playmenu_leave) V0(journal_leave) V0(pxochat_leave_thunk)
V0(options_leave) V0(dialogue_leave) V0(mainmenu_leave) V0(gamelist_leave) V0(charselect_leave) V0(gamecreate_leave)
V0(levelselect_leave) V0(itemtrade_leave) V0(assess_leave) V0(credits_leave) V0(help_leave)
V0(hud_init) V0(status_init) V0(automap_init) V0(spells_init) V0(skills_init) V0(buysell_init) V0(playmenu_init)
V0(journal_init) V0(pxochat_init) V0(mainmenu_init) V0(gamelist_init) V0(mp_charselect_init) V0(gamecreate_init)
V0(mp_levelselect_init) V0(itemtrade_init) V0(credits_init)
void inventory_init(bool open_mode) { CALL("inventory_init"); lg(*(unsigned char *)&open_mode); }
void pickup_init(container *c) { CALL("pickup_init"); lg((uint64_t)(uintptr_t)c); }
void saveload_init(bool save_mode, bool in_game) { CALL("saveload_init"); lg(*(unsigned char *)&save_mode); lg(in_game); }
void options_init(bool in_game) { CALL("options_init"); lg(in_game); }
void dialogue_init(const char *name) { CALL("dialogue_init"); lg(sh(name)); }
void assess_init(Character *target) { CALL("assess_init"); lg(oid(target)); }
void help_init(bool in_game) { CALL("help_init"); lg(in_game); }
// interface_init_global's and interface_load_all's lists.
V0(bs_cameras_parse_table) V0(mp_charcreate_load_bitmaps) V0(gamecreate_load_bitmaps) V0(gamelist_load_bitmaps)
V0(inv_cameras_parse_table) V0(mp_levelselect_load_bitmaps) V0(mainmenu_load_bitmaps) V0(options_load_bitmaps)
V0(pxochat_load_bitmaps) V0(saveload_load_bitmaps) V0(status_cameras_parse_table)
V0(assess_load_bitmaps) V0(automap_load_bitmaps) V0(buysell_load_bitmaps) V0(dialogue_load_bitmaps)
V0(hud_load_bitmaps) V0(inventory_load_bitmaps) V0(item_info_popup_load_bitmaps) V0(itemtrade_load_bitmaps)
V0(journal_load_bitmaps) V0(chat_reset) V0(pickup_load_bitmaps) V0(playmenu_load_bitmaps) V0(skills_load_bitmaps)
V0(spells_load_bitmaps) V0(status_load_bitmaps) V0(help_reset_page) V0(tutorial_reset) V0(worldmap_load_overlay)
// screen_refresh_table's entries.
V0(inventory_refresh_for_character) V0(status_refresh_for_character) V0(spells_refresh_for_character)
V0(skills_refresh_for_character)
// Characters, players, lights.
Player *player_from_handle(int h)
{
    uint64_t k = CALL("player_from_handle"); lg(h);
    // a party member only (the game's player_from_handle finds records of the party list)
    return h >= 100 && h < 100 + party_count && ans_bool(k, 90) ? players[h - 100] : NULL;
}
Character *living_from_handle(int h)
{
    uint64_t k = CALL("living_from_handle"); lg(h);
    return h >= 100 && h < 100 + NCHAR && ans_bool(k, 85) ? chars[h - 100] : NULL;
}
void party_select_member(Player *p) { CALL("party_select_member"); lg(oid(p)); }
void bm_set_reduced(int bm, bool reduce) { CALL("bm_set_reduced"); lg(bm); lg(reduce); }
void statscreen_load_anim(Character *c, int heavy) { CALL("statscreen_load_anim"); lg(oid(c)); lg(heavy); }
void statscreen_unload_anim(Character *c) { CALL("statscreen_unload_anim"); lg(oid(c)); }
void *charinfo_get_multi_appearance(char_info *info) { CALL("charinfo_get_multi_appearance"); lg(oid(info)); return multi_textures; }
vfx_instance *vfx_load(const char *name, int a)
{
    uint64_t h = CALL("vfx_load"); lg(sh(name)); lg(a);
    return ans_bool(h, 80) ? (vfx_instance *)vfx_mem[1] : NULL;
}
void vfx_instance_free(vfx_instance *v) { CALL("vfx_instance_free"); lg(oid(v)); }
vfx_base *effect_get_base(int id) { CALL("effect_get_base"); lg(id); return (vfx_base *)base_mem; }
int light_create_point(const vector3 *pos, float inner, float outer, float intensity, float r, float g, float b, bool dynamic)
{
    uint64_t h = CALL("light_create_point");
    lg(fb(pos->x)); lg(fb(pos->y)); lg(fb(pos->z)); lg(fb(inner)); lg(fb(outer)); lg(fb(intensity));
    lg(fb(r)); lg(fb(g)); lg(fb(b)); lg(dynamic);
    return ans_int(h, 64);
}
void light_delete(int h) { CALL("light_delete"); lg(h); }
void light_set_all_enabled(bool on) { CALL("light_set_all_enabled"); lg(on); }
void lights_set_max_per_object(int n) { CALL("lights_set_max_per_object"); lg(n); lights_max_per_object = n; }
// The message box callback the tests pass.
static void test_callback(int choice) { CALL("test_callback"); lg(choice); }

// ---- The public names: the C++ bodies (the glue's own are renamed by the tool) -----------------------------------------

int new_icam_find(void *table, const char *name) { return cpp_new_icam_find(table, name); }
void new_icam_get(void *table, const char *name, matrix *orient, vector3 *pos) { cpp_new_icam_get(table, name, orient, pos); }
void interface_init_global() { cpp_interface_init_global(); }
void interface_reset_state() { cpp_interface_reset_state(); }
void interface_load_all() { cpp_interface_load_all(); }
int interface_frame(int key) { return cpp_interface_frame(key); }
void ui_tooltip_hide_on_mouse_activity(int key) { cpp_ui_tooltip_hide_on_mouse_activity(key); }
void interface_draw() { cpp_interface_draw(); }
void ui_tooltip_draw() { cpp_ui_tooltip_draw(); }
void hud_draw_message() { cpp_hud_draw_message(); }
void hud_draw_chain_message() { cpp_hud_draw_chain_message(); }
void interface_pulse_update(float frametime) { cpp_interface_pulse_update(frametime); }
void interface_set_view_clip() { cpp_interface_set_view_clip(); }
void ui_load_model_lights() { cpp_ui_load_model_lights(); }
void ui_model_lights_reset() { cpp_ui_model_lights_reset(); }
void ui_3d_begin(vector3 *pos) { cpp_ui_3d_begin(pos); }
void ui_3d_end() { cpp_ui_3d_end(); }
int interface_get_screen() { return cpp_interface_get_screen(); }
void interface_set_screen(int id, void *arg) { cpp_interface_set_screen(id, arg); }
bool interface_screen_is_fullscreen() { return cpp_interface_screen_is_fullscreen(); }
bool interface_mouse_over_panel() { return cpp_interface_mouse_over_panel(); }
void interface_refresh_cur_screen() { cpp_interface_refresh_cur_screen(); }
void statscreen_set_reduced_textures(int reduced) { cpp_statscreen_set_reduced_textures(reduced); }
void statscreen_refresh_anim(Character *c) { cpp_statscreen_refresh_anim(c); }
void statscreen_clone_instance(int loco_anim) { cpp_statscreen_clone_instance(loco_anim); }
void statscreen_restore_instance() { cpp_statscreen_restore_instance(); }
Character *party_find_next_member(bool s) { return cpp_party_find_next_member(s); }
Character *party_find_prev_member(bool s) { return cpp_party_find_prev_member(s); }
void statscreen_show_next_member(bool s) { cpp_statscreen_show_next_member(s); }
void statscreen_show_prev_member(bool s) { cpp_statscreen_show_prev_member(s); }
int party_cycle(int forward) { return cpp_party_cycle(forward); }
bool point_in_rect(int px, int py, int x, int y, int w, int h) { return cpp_point_in_rect(px, py, x, y, w, h); }
float ui_get_scale() { return cpp_ui_get_scale(); }
void ui_draw_panel_frame(int x, int y, int w, int h) { cpp_ui_draw_panel_frame(x, y, w, h); }
void ui_draw_text_box(int x, int y, int w, int h) { cpp_ui_draw_text_box(x, y, w, h); }
void ui_choice_popup_show(const char *t, int x, int y, int n, char **it, int a, int b, int c) { cpp_ui_choice_popup_show(t, x, y, n, it, a, b, c); }
void ClearFrameFlag5bd77c() { cpp_ClearFrameFlag5bd77c(); }
int ui_choice_popup_frame(int key) { return cpp_ui_choice_popup_frame(key); }
int ui_choice_popup_handle_click(int key) { return cpp_ui_choice_popup_handle_click(key); }
int ui_choice_popup_hit_test() { return cpp_ui_choice_popup_hit_test(); }
int ui_choice_popup_update_buttons() { return cpp_ui_choice_popup_update_buttons(); }
int ui_choice_popup_wait_release() { return cpp_ui_choice_popup_wait_release(); }
void ui_choice_popup_draw() { cpp_ui_choice_popup_draw(); }
bool ui_choice_popup_is_active() { return cpp_ui_choice_popup_is_active(); }
void ui_message_box_show(const char *t, const char *x_, int x, int y, int n, char **b, void (*cb)(int), int f)
{
    cpp_ui_message_box_show(t, x_, x, y, n, b, cb, f);
}
void ClearFrameFlag5bd504() { cpp_ClearFrameFlag5bd504(); }
bool ui_message_box_frame(int key) { return cpp_ui_message_box_frame(key); }
int ui_message_box_handle_click(int key) { return cpp_ui_message_box_handle_click(key); }
int ui_message_box_hit_test() { return cpp_ui_message_box_hit_test(); }
int ui_message_box_update_buttons() { return cpp_ui_message_box_update_buttons(); }
void ui_message_box_draw() { cpp_ui_message_box_draw(); }
bool ui_message_box_is_active() { return cpp_ui_message_box_is_active(); }
void ui_bitmap_scaled(int bm, int x, int y, gr::Mode mode) { cpp_ui_bitmap_scaled(bm, x, y, mode); }
void ui_clear_pick_overrides() { cpp_ui_clear_pick_overrides(); }
bool ui_get_pick_screen_override(float *x, float *y) { return cpp_ui_get_pick_screen_override(x, y); }
bool ui_get_pick_world_override(vector3 *pos) { return cpp_ui_get_pick_world_override(pos); }
void game_draw_leader_marker() { cpp_game_draw_leader_marker(); }
void ui_input_lock() { cpp_ui_input_lock(); }
void ui_input_unlock() { cpp_ui_input_unlock(); }
void options_draw_version() { cpp_options_draw_version(); }
void ui_tooltip_set(int x, int y, int w, int h, const char *text) { cpp_ui_tooltip_set(x, y, w, h, text); }
void interface_start_input_delay() { cpp_interface_start_input_delay(); }
bool interface_input_ready() { return cpp_interface_input_ready(); }
void cutscene_draw_loading() { cpp_cutscene_draw_loading(); }
void cutscene_begin_loading(int total) { cpp_cutscene_begin_loading(total); }
void cutscene_loading_finish() { cpp_cutscene_loading_finish(); }
void hud_show_message(const char *text) { cpp_hud_show_message(text); }
void hud_show_chain_message(const char *text) { cpp_hud_show_chain_message(text); }
void color_pulse_scale(float *r, float *g, float *b, float bias) { cpp_color_pulse_scale(r, g, b, bias); }
void ui_apply_pulse_rgb(float *r, float *g, float *b, float o) { cpp_ui_apply_pulse_rgb(r, g, b, o); }
void cmd_show_ui() { cpp_cmd_show_ui(); }

// ---- The world: what a call can write, saved and compared --------------------------------------------------------------

struct region { void *p; size_t n; };
#define R_(v) { (void *)&(v), sizeof(v) }
static region regions[] = {
    R_(ui_choice_popup), R_(ui_choice_popup_flags), R_(ui_choice_popup_mouse_mode), R_(ui_message_box),
    R_(ui_message_box_flags), R_(ui_message_box_callback), R_(ui_message_box_mouse_mode), R_(ui_message_box_paused),
    R_(ui_tooltip_rect_x), R_(ui_tooltip_rect_y), R_(ui_tooltip_rect_w), R_(ui_tooltip_rect_h), R_(ui_tooltip_x),
    R_(ui_tooltip_y), R_(ui_tooltip_text_w), R_(ui_tooltip_text_h), R_(ui_tooltip_text), R_(ui_tooltip_visible),
    R_(interface_input_delay_timer), R_(hud_message_timer), R_(hud_chain_message_timer), R_(hud_message_text),
    R_(hud_chain_message_text), R_(interface_pulse_time), R_(ui_pulse_scale_phase), R_(ui_pulse_rgb_phase),
    R_(ui_pick_screen_override_on), R_(ui_pick_world_override_on), R_(ui_pick_override_x), R_(ui_pick_override_y),
    R_(ui_pick_world_override_pos), R_(ui_using_list_item), R_(ui_using_equipped_item), R_(ui_input_locked),
    R_(ui_model_lights_vfx), R_(interface_cur_screen), R_(status_character), R_(hud_target_mode),
    R_(statscreen_saved_instance), R_(ui_3d_saved_ambient_r), R_(ui_3d_saved_ambient_g), R_(ui_3d_saved_ambient_b),
    R_(ui_3d_saved_max_lights), R_(ui_3d_lights), R_(ui_3d_light_count), R_(cutscene_loading_total),
    R_(cutscene_loading_progress), R_(cutscene_loading_bm), R_(leader_marker_phase), R_(cursoricon_chain_bm),
    R_(cursoricon_incidental_bm), R_(cursoricon_quest_bm), R_(cursorspot_focus_bm), R_(cursorspot_focus_large_bm),
    R_(message_popup_bkgrnd_bm), R_(ui_scale), R_(ui_scale_640), R_(ui_hires), R_(interface_view_fov),
    R_(ui_pending_use_skill), R_(ui_character_instance), R_(game_flags), R_(camera_fov), R_(light_ambient_r),
    R_(light_ambient_g), R_(light_ambient_b), R_(lights_max_per_object), R_(char_mem), R_(player_mem), R_(ci_mem),
    R_(light_mem), R_(vfx_mem), R_(icam_mem), R_(out_orient), R_(out_pos), R_(out_f), R_(popup_values),
    R_(popup_enabled),
};
enum { NREG = sizeof regions / sizeof regions[0] };
static size_t world_size()
{
    size_t n = 0;
    for (int i = 0; i < NREG; i++)
        n += regions[i].n;
    return n;
}
static void world_get(unsigned char *buf)
{
    for (int i = 0; i < NREG; i++) {
        memcpy(buf, regions[i].p, regions[i].n);
        buf += regions[i].n;
    }
}
static void world_set(const unsigned char *buf)
{
    for (int i = 0; i < NREG; i++) {
        memcpy(regions[i].p, buf, regions[i].n);
        buf += regions[i].n;
    }
}
static int world_first_diff(const unsigned char *a, const unsigned char *b)
{
    for (int i = 0; i < NREG; i++) {
        if (memcmp(a, b, regions[i].n))
            return i;
        a += regions[i].n;
        b += regions[i].n;
    }
    return -1;
}

static uint64_t rng;
static uint64_t rnd() { rng = mix(rng + 0x9e3779b97f4a7c15ull); return rng; }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }
static float rndf(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() % 100000) / 100000.0f; }

static const char *const names[] = { "Short Sword", "short sword", "Joseph", "Flece", "Rosalind", "Jekhar", "Unknown",
                                     "" };
static void rnd_text(char *out, int maxlen)
{
    int n = rndi(maxlen + 1);
    for (int i = 0; i < n; i++)
        out[i] = (char)('a' + rndi(26));
    out[n] = 0;
}

static void random_world()
{
    // characters
    for (int i = 0; i < NCHAR; i++) {
        Character *c = chars[i];
        c->handle = 100 + i;
        c->flags = (unsigned)(rnd() & 0x18b);
        c->type = rndi(4) ? 7 : rndi(8);
        c->anim_statscreen = rndi(3) - 1;
        for (int k = 0; k < 17; k++)
            c->loco_anims[k] = rndi(500);
        c->equipment[7] = rndi(3) ? (item_info *)item_mem[rndi(2)] : NULL;
        c->info = (char_info *)info_mem[rndi(2)];
        c->pos.x = rndf(-100, 100); c->pos.y = rndf(-10, 10); c->pos.z = rndf(-100, 100);
        c->instance = (character_instance *)ci_mem[rndi(3)];
    }
    for (int i = 0; i < 2; i++) {
        ((item_info *)item_mem[i])->type = (ItemType *)itype_mem[i];
        ((ItemType *)itype_mem[i])->slot = rndi(2) ? 8 : rndi(10);
        ((char_info *)info_mem[i])->flags = (unsigned)(rnd() & 0x10001);
        ((char_info *)info_mem[i])->size = 1 + rndi(2);
    }
    for (int i = 0; i < 3; i++)
        ((character_instance *)ci_mem[i])->character = (ca_character *)cac_mem;
    ((ca_character *)cac_mem)->mesh = (ca_mesh *)mesh_mem;
    ((ca_mesh *)mesh_mem)->vim = (ca_vim *)vim_mem;
    ((ca_vim *)vim_mem)->num_textures = rndi(7);
    for (int k = 0; k < 6; k++) {
        ((ca_vim *)vim_mem)->textures[k] = rndi(3000);
        multi_textures[k] = rndi(3000);
    }
    memcpy(&ui_character_instance, ci_mem[0], sizeof(character_instance));
    // the living list: a random subset, in a random order
    Character *prev = &living_list;
    for (int i = 0; i < NCHAR; i++)
        if (rndi(3)) {
            prev->live_next = chars[i];
            prev = chars[i];
        }
    prev->live_next = &living_list;
    // the party: players 0..n-1 in a circle through party_list; player i is character i
    int np = 1 + rndi(NPLAYER);
    party_count = np;
    Player *pp = &party_list;
    for (int i = 0; i < np; i++) {
        Player *p = players[i];
        p->handle = 100 + i;
        p->mp_owner = rndi(3) ? (mp_player *)mpp_mem : NULL;
        pp->next = p;
        p->prev = pp;
        pp = p;
    }
    pp->next = &party_list;
    party_list.prev = pp;
    party_leader = players[rndi(np)];
    mp_local_player = (mp_player *)mpp_mem;
    ((mp_player *)mpp_mem)->object = players[rndi(np)];
    cur_character = rndi(5) ? chars[rndi(NCHAR)] : NULL;
    cur_summon = rndi(2) ? chars[rndi(NCHAR)] : NULL;
    status_character = rndi(4) ? chars[rndi(NCHAR)] : NULL;
    statscreen_saved_instance = (character_instance *)ci_mem[rndi(3)];
    Summoner_options.texture_quality = rndi(3);
    // lights
    int nl = rndi(NLIGHT + 1);
    vfx_instance *v = (vfx_instance *)vfx_mem[0];
    v->id_bits = (unsigned)rnd();
    ((vfx_instance *)vfx_mem[1])->id_bits = (unsigned)rnd();
    v->lights = nl ? (vfx_light_desc *)light_mem[0] : NULL;
    ((vfx_instance *)vfx_mem[1])->lights = nl > 1 ? (vfx_light_desc *)light_mem[1] : NULL;
    bool circular = rndi(2);
    for (int i = 0; i < NLIGHT; i++) {
        vfx_light_desc *l = (vfx_light_desc *)light_mem[i];
        l->pos.x = rndf(-50, 50); l->pos.y = rndf(-50, 50); l->pos.z = rndf(-50, 50);
        l->range = (short)(rndi(0x8000) - 0x2000);
        l->r = (ubyte)rndi(256); l->g = (ubyte)rndi(256); l->b = (ubyte)rndi(256);
        l->next = i + 1 < nl ? (vfx_light_desc *)light_mem[i + 1] : circular ? (vfx_light_desc *)light_mem[0] : NULL;
    }
    ((vfx_base *)base_mem)->light_tracks = track_mem;
    ui_model_lights_vfx = rndi(4) ? v : NULL;
    ui_3d_light_count = rndi(3);
    for (int i = 0; i < 10; i++)
        ui_3d_lights[i] = rndi(64);
    lights_max_per_object = rndi(12);
    light_ambient_r = rndf(0, 1); light_ambient_g = rndf(0, 1); light_ambient_b = rndf(0, 1);
    ui_3d_saved_ambient_r = rndf(0, 1); ui_3d_saved_ambient_g = rndf(0, 1); ui_3d_saved_ambient_b = rndf(0, 1);
    ui_3d_saved_max_lights = rndi(12);
    // the interface
    game_flags = (int)(rnd() & 0x2a3);
    resolution_index = rndi(3);
    cur_level_index = rndi(4) ? rndi(60) : 4;
    game_mouse_x = rndi(1400) - 50;
    game_mouse_y = rndi(1000) - 50;
    reported_frametime = rndf(0, 0.25f);
    camera_fov = rndf(0.5f, 2.0f);
    interface_view_fov = rndf(0.5f, 2.0f);
    interface_cur_screen = rndi(26) - 1;   // -1..24: the switches' ranges
    ui_input_locked = rndi(4) == 0;
    itemtrade_gold_input_active = rndi(2);
    hud_target_mode = rndi(4) - 1;
    ui_pending_use_skill = 0x20 + rndi(0x20);
    ui_tooltip_visible = rndi(2);
    ui_tooltip_rect_x = rndi(1200); ui_tooltip_rect_y = rndi(900); ui_tooltip_rect_w = rndi(300); ui_tooltip_rect_h = rndi(200);
    ui_tooltip_x = rndi(1200) - 20; ui_tooltip_y = rndi(900) - 20;
    ui_tooltip_text_w = rndi(300); ui_tooltip_text_h = rndi(30);
    rnd_text(ui_tooltip_text, 63);
    ui_tooltip_pad_left = rndi(3); ui_tooltip_pad_right = rndi(3); ui_tooltip_pad_top = rndi(3); ui_tooltip_pad_bottom = rndi(3);
    for (int r = 0; r < 3; r++)
        ui_tooltip_offset_y[r] = -rndi(10);
    interface_input_delay_timer.value = rndi(2000) - 1;
    hud_message_timer.value = rndi(2000) - 1;
    hud_chain_message_timer.value = rndi(2000) - 1;
    rnd_text(hud_message_text, 63);
    rnd_text(hud_chain_message_text, 15);
    interface_pulse_time = rndf(0, 1000);
    ui_pulse_scale_phase = rndf(0, 1);
    ui_pulse_rgb_phase = rndf(0, 1);
    ui_pick_screen_override_on = rndi(2); ui_pick_world_override_on = rndi(2);
    ui_pick_override_x = rndf(-1, 2); ui_pick_override_y = rndf(-1, 2);
    ui_pick_world_override_pos.x = rndf(-9, 9); ui_pick_world_override_pos.y = rndf(-9, 9); ui_pick_world_override_pos.z = rndf(-9, 9);
    ui_using_list_item = rndi(2); ui_using_equipped_item = rndi(2);
    ui_scale = rndf(0.5f, 2.5f);
    ui_hires = rndi(2);
    cutscene_loading_total = rndi(8) ? rndi(30) : 0;
    cutscene_loading_progress = rndi(40);
    cutscene_loading_bm = rndi(3) - 1;
    message_popup_bkgrnd_bm = rndi(3) - 1;
    cursorspot_focus_bm = rndi(100); cursorspot_focus_large_bm = rndi(100);
    leader_marker_phase = rndf(-10, 370);
    calling_a_command_function = rndi(2); checking_status_for_command = rndi(2); doing_help_for_comand = rndi(2);
    cutscene_data = (cutscene_entry *)cutscene_mem;
    *(int *)(cutscene_mem + 4) = rndi(4);
    // the choice popup
    ui_choice_popup_flags = (unsigned)(rnd() & 0xc000000f);
    ui_choice_popup_mouse_mode = rndi(5) - 1;
    if (rndi(2))
        rnd_text(ui_choice_popup.title, 30);
    else
        ui_choice_popup.title[0] = 0;
    ui_choice_popup.x = rndi(1000); ui_choice_popup.y = rndi(800);
    ui_choice_popup.w = rndi(400); ui_choice_popup.h = rndi(300);
    ui_choice_popup.count = rndi(17);
    for (int i = 0; i < 16; i++) {
        rnd_text(strpool[i], 20);
        popup_items[i] = strpool[i];
        ui_choice_popup.choices[i] = strpool[i];
        popup_values[i] = (int)(rnd() & 0x3ff);
        popup_enabled[i] = rndi(4) != 0;
    }
    ui_choice_popup.values = popup_values;
    ui_choice_popup.enabled = rndi(2) ? popup_enabled : NULL;
    ui_choice_popup.hover = rndi(18) - 1;
    if (ui_choice_popup.hover >= ui_choice_popup.count)
        ui_choice_popup.hover = -1;   // the values array is read at hover (in range in the game)
    // the message box
    ui_message_box_flags = (unsigned)(rnd() & 0xc0000003);
    ui_message_box_mouse_mode = rndi(4) - 1;
    rnd_text(ui_message_box.title, 32);
    rnd_text(ui_message_box.text, 255);
    ui_message_box.x = rndi(1000); ui_message_box.y = rndi(800);
    ui_message_box.button_count = rndi(4);
    for (int i = 0; i < 3; i++)
        rnd_text(ui_message_box.button_labels[i], 31);
    ui_message_box.hover_button = rndi(5) - 1;
    ui_message_box_callback = rndi(4) ? test_callback : NULL;
    ui_message_box_paused = rndi(2);
    // the icam table
    int *count = (int *)icam_mem;
    *count = rndi(12);
    for (int i = 0; i < 12; i++) {
        icam_mem[0x25 + i] = (unsigned char)rndi(2);
        *(uint16_t *)(icam_mem + 0x226 + 2 * i) = (uint16_t)rndi(8);
        float *o = (float *)(icam_mem + 0x628 + 12 * i), *a = (float *)(icam_mem + 0x1e28 + 12 * i);
        for (int k = 0; k < 3; k++) {
            o[k] = rndf(-5, 5);
            a[k] = rndf(-400, 400);
        }
    }
    for (int i = 0; i < 8; i++) {
        item_types[i].name = names[rndi(8)];
        char_infos[i].name = names[rndi(8)];
    }
    memset(&out_orient, 0x11, sizeof out_orient);
    memset(&out_pos, 0x22, sizeof out_pos);
    for (int i = 0; i < 4; i++)
        out_f[i] = rndi(5) ? rndf(-1, 3) : (rndi(2) ? NAN : 0.0f);
}

static const char *const fn_names[RS_UI_CORE_FN_COUNT] = {
    "new_icam_find", "new_icam_get", "interface_init_global", "interface_reset_state", "interface_load_all",
    "interface_frame", "ui_tooltip_hide_on_mouse_activity", "interface_draw", "ui_tooltip_draw", "hud_draw_message",
    "hud_draw_chain_message", "interface_pulse_update", "interface_set_view_clip", "ui_load_model_lights",
    "ui_model_lights_reset", "ui_3d_begin", "ui_3d_end", "interface_get_screen", "interface_set_screen",
    "interface_screen_is_fullscreen", "interface_mouse_over_panel", "interface_refresh_cur_screen",
    "statscreen_set_reduced_textures", "statscreen_refresh_anim", "statscreen_clone_instance",
    "statscreen_restore_instance", "party_find_next_member", "party_find_prev_member", "statscreen_show_next_member",
    "statscreen_show_prev_member", "party_cycle", "point_in_rect", "ui_get_scale", "ui_draw_panel_frame",
    "ui_draw_text_box", "ui_choice_popup_show", "ClearFrameFlag5bd77c", "ui_choice_popup_frame",
    "ui_choice_popup_handle_click", "ui_choice_popup_hit_test", "ui_choice_popup_update_buttons",
    "ui_choice_popup_wait_release", "ui_choice_popup_draw", "ui_choice_popup_is_active", "ui_message_box_show",
    "ClearFrameFlag5bd504", "ui_message_box_frame", "ui_message_box_handle_click", "ui_message_box_hit_test",
    "ui_message_box_update_buttons", "ui_message_box_draw", "ui_message_box_is_active", "ui_bitmap_scaled",
    "ui_clear_pick_overrides", "ui_get_pick_screen_override", "ui_get_pick_world_override", "game_draw_leader_marker",
    "ui_input_lock", "ui_input_unlock", "options_draw_version", "ui_tooltip_set", "interface_start_input_delay",
    "interface_input_ready", "cutscene_draw_loading", "cutscene_begin_loading", "cutscene_loading_finish",
    "hud_show_message", "hud_show_chain_message", "color_pulse_scale", "ui_apply_pulse_rgb", "cmd_show_ui",
};

struct args_t {
    int i[8];
    float f;
    const char *s, *s2;
    char *text;
    static char textbuf[128];
};
char args_t::textbuf[128];
static const int keys[] = { 0, 0, 0, KEY_ESC, KEY_ESC, 0x02, 0x10, 0x1c, 0x3b };

static long long fbits(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }

// One side of a call: returns the function's result as an integer (0 for void; float bits; a pointer's object id).
static long long run(int f, bool rust, const args_t &a)
{
#define V(id, name, ...) case id: rust ? rs_ui_core_##name(__VA_ARGS__) : cpp_##name(__VA_ARGS__); return 0;
#define R(id, name, ...) case id: return (long long)(rust ? rs_ui_core_##name(__VA_ARGS__) : cpp_##name(__VA_ARGS__));
#define P(id, name, ...) case id: return (long long)oid(rust ? rs_ui_core_##name(__VA_ARGS__) : cpp_##name(__VA_ARGS__));
    gr::Mode mode = gr_bitmap_wrap_mode;
    memcpy(&mode, &a.i[3], 4);
    unsigned mode_bits = (unsigned)a.i[3];
    switch (f) {
    R(RS_UI_CORE_NEW_ICAM_FIND, new_icam_find, icam_mem, a.s)
    V(RS_UI_CORE_NEW_ICAM_GET, new_icam_get, icam_mem, a.s, &out_orient, &out_pos)
    V(RS_UI_CORE_INTERFACE_INIT_GLOBAL, interface_init_global)
    V(RS_UI_CORE_INTERFACE_RESET_STATE, interface_reset_state)
    V(RS_UI_CORE_INTERFACE_LOAD_ALL, interface_load_all)
    R(RS_UI_CORE_INTERFACE_FRAME, interface_frame, a.i[0])
    V(RS_UI_CORE_UI_TOOLTIP_HIDE_ON_MOUSE_ACTIVITY, ui_tooltip_hide_on_mouse_activity, a.i[0])
    V(RS_UI_CORE_INTERFACE_DRAW, interface_draw)
    V(RS_UI_CORE_UI_TOOLTIP_DRAW, ui_tooltip_draw)
    V(RS_UI_CORE_HUD_DRAW_MESSAGE, hud_draw_message)
    V(RS_UI_CORE_HUD_DRAW_CHAIN_MESSAGE, hud_draw_chain_message)
    V(RS_UI_CORE_INTERFACE_PULSE_UPDATE, interface_pulse_update, a.f)
    V(RS_UI_CORE_INTERFACE_SET_VIEW_CLIP, interface_set_view_clip)
    V(RS_UI_CORE_UI_LOAD_MODEL_LIGHTS, ui_load_model_lights)
    V(RS_UI_CORE_UI_MODEL_LIGHTS_RESET, ui_model_lights_reset)
    V(RS_UI_CORE_UI_3D_BEGIN, ui_3d_begin, &out_pos)
    V(RS_UI_CORE_UI_3D_END, ui_3d_end)
    R(RS_UI_CORE_INTERFACE_GET_SCREEN, interface_get_screen)
    V(RS_UI_CORE_INTERFACE_SET_SCREEN, interface_set_screen, a.i[0], a.i[1] ? (void *)setscreen_arg : NULL)
    R(RS_UI_CORE_INTERFACE_SCREEN_IS_FULLSCREEN, interface_screen_is_fullscreen)
    R(RS_UI_CORE_INTERFACE_MOUSE_OVER_PANEL, interface_mouse_over_panel)
    V(RS_UI_CORE_INTERFACE_REFRESH_CUR_SCREEN, interface_refresh_cur_screen)
    V(RS_UI_CORE_STATSCREEN_SET_REDUCED_TEXTURES, statscreen_set_reduced_textures, a.i[0])
    V(RS_UI_CORE_STATSCREEN_REFRESH_ANIM, statscreen_refresh_anim, a.i[1] ? chars[(unsigned)a.i[2] % NCHAR] : NULL)
    V(RS_UI_CORE_STATSCREEN_CLONE_INSTANCE, statscreen_clone_instance, a.i[0])
    V(RS_UI_CORE_STATSCREEN_RESTORE_INSTANCE, statscreen_restore_instance)
    P(RS_UI_CORE_PARTY_FIND_NEXT_MEMBER, party_find_next_member, a.i[1] != 0)
    P(RS_UI_CORE_PARTY_FIND_PREV_MEMBER, party_find_prev_member, a.i[1] != 0)
    V(RS_UI_CORE_STATSCREEN_SHOW_NEXT_MEMBER, statscreen_show_next_member, a.i[1] != 0)
    V(RS_UI_CORE_STATSCREEN_SHOW_PREV_MEMBER, statscreen_show_prev_member, a.i[1] != 0)
    R(RS_UI_CORE_PARTY_CYCLE, party_cycle, a.i[1])
    R(RS_UI_CORE_POINT_IN_RECT, point_in_rect, a.i[0], a.i[1], a.i[2], a.i[3], a.i[4], a.i[5])
    case RS_UI_CORE_UI_GET_SCALE: return fbits(rust ? rs_ui_core_ui_get_scale() : cpp_ui_get_scale());
    V(RS_UI_CORE_UI_DRAW_PANEL_FRAME, ui_draw_panel_frame, a.i[0], a.i[1], a.i[2], a.i[4])
    V(RS_UI_CORE_UI_DRAW_TEXT_BOX, ui_draw_text_box, a.i[0], a.i[1], a.i[2], a.i[4])
    V(RS_UI_CORE_UI_CHOICE_POPUP_SHOW, ui_choice_popup_show, a.s, a.i[0] - 600, a.i[1] - 400, a.i[5], a.i[6] ? popup_items : NULL,
      a.i[7], (int)(intptr_t)popup_values, a.i[2] & 1 ? (int)(intptr_t)popup_enabled : 0)
    case RS_UI_CORE_CLEAR_FRAME_FLAG_5BD77C: rust ? rs_ui_core_clear_frame_flag_5bd77c() : cpp_ClearFrameFlag5bd77c(); return 0;
    R(RS_UI_CORE_UI_CHOICE_POPUP_FRAME, ui_choice_popup_frame, a.i[0])
    R(RS_UI_CORE_UI_CHOICE_POPUP_HANDLE_CLICK, ui_choice_popup_handle_click, a.i[0])
    R(RS_UI_CORE_UI_CHOICE_POPUP_HIT_TEST, ui_choice_popup_hit_test)
    R(RS_UI_CORE_UI_CHOICE_POPUP_UPDATE_BUTTONS, ui_choice_popup_update_buttons)
    R(RS_UI_CORE_UI_CHOICE_POPUP_WAIT_RELEASE, ui_choice_popup_wait_release)
    V(RS_UI_CORE_UI_CHOICE_POPUP_DRAW, ui_choice_popup_draw)
    R(RS_UI_CORE_UI_CHOICE_POPUP_IS_ACTIVE, ui_choice_popup_is_active)
    V(RS_UI_CORE_UI_MESSAGE_BOX_SHOW, ui_message_box_show, a.s, a.s2, a.i[0] - 600, a.i[1] - 400, a.i[5] % 6, popup_items,
      a.i[2] & 1 ? test_callback : NULL, a.i[7])
    case RS_UI_CORE_CLEAR_FRAME_FLAG_5BD504: rust ? rs_ui_core_clear_frame_flag_5bd504() : cpp_ClearFrameFlag5bd504(); return 0;
    R(RS_UI_CORE_UI_MESSAGE_BOX_FRAME, ui_message_box_frame, a.i[0])
    R(RS_UI_CORE_UI_MESSAGE_BOX_HANDLE_CLICK, ui_message_box_handle_click, a.i[0])
    R(RS_UI_CORE_UI_MESSAGE_BOX_HIT_TEST, ui_message_box_hit_test)
    R(RS_UI_CORE_UI_MESSAGE_BOX_UPDATE_BUTTONS, ui_message_box_update_buttons)
    V(RS_UI_CORE_UI_MESSAGE_BOX_DRAW, ui_message_box_draw)
    R(RS_UI_CORE_UI_MESSAGE_BOX_IS_ACTIVE, ui_message_box_is_active)
    case RS_UI_CORE_UI_BITMAP_SCALED:
        if (rust) rs_ui_core_ui_bitmap_scaled(a.i[2] - 1, a.i[0], a.i[1], mode_bits); else cpp_ui_bitmap_scaled(a.i[2] - 1, a.i[0], a.i[1], mode);
        return 0;
    V(RS_UI_CORE_UI_CLEAR_PICK_OVERRIDES, ui_clear_pick_overrides)
    R(RS_UI_CORE_UI_GET_PICK_SCREEN_OVERRIDE, ui_get_pick_screen_override, &out_f[0], &out_f[1])
    R(RS_UI_CORE_UI_GET_PICK_WORLD_OVERRIDE, ui_get_pick_world_override, &out_pos)
    V(RS_UI_CORE_GAME_DRAW_LEADER_MARKER, game_draw_leader_marker)
    V(RS_UI_CORE_UI_INPUT_LOCK, ui_input_lock)
    V(RS_UI_CORE_UI_INPUT_UNLOCK, ui_input_unlock)
    V(RS_UI_CORE_OPTIONS_DRAW_VERSION, options_draw_version)
    V(RS_UI_CORE_UI_TOOLTIP_SET, ui_tooltip_set, a.i[0], a.i[1], a.i[2], a.i[4], a.text)
    V(RS_UI_CORE_INTERFACE_START_INPUT_DELAY, interface_start_input_delay)
    R(RS_UI_CORE_INTERFACE_INPUT_READY, interface_input_ready)
    V(RS_UI_CORE_CUTSCENE_DRAW_LOADING, cutscene_draw_loading)
    V(RS_UI_CORE_CUTSCENE_BEGIN_LOADING, cutscene_begin_loading, a.i[5])
    V(RS_UI_CORE_CUTSCENE_LOADING_FINISH, cutscene_loading_finish)
    V(RS_UI_CORE_HUD_SHOW_MESSAGE, hud_show_message, a.text)
    V(RS_UI_CORE_HUD_SHOW_CHAIN_MESSAGE, hud_show_chain_message, a.text)
    V(RS_UI_CORE_COLOR_PULSE_SCALE, color_pulse_scale, &out_f[0], &out_f[1], &out_f[2], a.f)
    V(RS_UI_CORE_UI_APPLY_PULSE_RGB, ui_apply_pulse_rgb, &out_f[0], &out_f[1], &out_f[2], a.f)
    V(RS_UI_CORE_CMD_SHOW_UI, cmd_show_ui)
    }
#undef V
#undef R
#undef P
    return 0;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    for (int i = 0; i < NCHAR; i++)
        chars[i] = (Character *)char_mem[i];
    for (int i = 0; i < NPLAYER; i++)
        players[i] = (Player *)player_mem[i];
    if ((uintptr_t)&ui_choice_popup > 0x7fffffffu || (uintptr_t)popup_values > 0x7fffffffu) {
        printf("ui_core difftest: linked above 2 GB (the int-cast pointers and PTR32 fields need the game's 0x400000 base)\n");
        return 2;
    }

    static log_t log_c, log_r;
    long calls[RS_UI_CORE_FN_COUNT] = { 0 }, diffs[RS_UI_CORE_FN_COUNT] = { 0 };
    long total = 0;
    size_t ws = world_size();
    unsigned char *w0 = (unsigned char *)malloc(ws), *wc = (unsigned char *)malloc(ws), *wr = (unsigned char *)malloc(ws);
    rng = seed * 0x2545f4914f6cdd1dull + 1;
    for (long c = 0; c < cases; c++) {
        int f = (int)(c % RS_UI_CORE_FN_COUNT);
        random_world();
        args_t a;
        for (int k = 0; k < 8; k++)
            a.i[k] = rndi(1200);
        a.i[0] = rndi(1400) - 50;
        a.i[1] = rndi(1000) - 50;
        a.i[2] = rndi(400) - 20;
        a.i[3] = (int)rnd();
        a.i[4] = rndi(300) - 10;
        a.i[5] = rndi(20) - 2;
        a.i[6] = rndi(8) != 0;
        a.i[7] = (int)(rnd() & 0xf);
        if (f == RS_UI_CORE_POINT_IN_RECT && rndi(2)) {   // a point on the rectangle's edges
            a.i[3] = rndi(900) - 20;   // y (the mode bits of the other functions)
            a.i[0] = a.i[2] + (rndi(2) ? a.i[4] : 0) + rndi(3) - 1;
            a.i[1] = a.i[3] + (rndi(2) ? a.i[5] : 0) + rndi(3) - 1;
        }
        if (f == RS_UI_CORE_INTERFACE_FRAME || f == RS_UI_CORE_UI_TOOLTIP_HIDE_ON_MOUSE_ACTIVITY || f == RS_UI_CORE_UI_CHOICE_POPUP_FRAME
            || f == RS_UI_CORE_UI_CHOICE_POPUP_HANDLE_CLICK || f == RS_UI_CORE_UI_MESSAGE_BOX_FRAME || f == RS_UI_CORE_UI_MESSAGE_BOX_HANDLE_CLICK)
            a.i[0] = keys[rndi((int)(sizeof keys / sizeof keys[0]))];
        if (f == RS_UI_CORE_INTERFACE_SET_SCREEN) {
            a.i[0] = rndi(26) - 1;
            a.i[1] = rndi(5) != 0;
            // the argument: a byte (bool screens) and, for the pointer screens, a pointer to a string or a character
            memset(setscreen_arg, 0, sizeof setscreen_arg);
            void *p = rndi(2) ? (void *)strpool[20] : (void *)chars[rndi(NCHAR)];
            if (a.i[0] == 4 || a.i[0] == 13 || a.i[0] == 20)
                memcpy(setscreen_arg, &p, sizeof p);
            else
                setscreen_arg[0] = (unsigned char)rndi(2);
        }
        if (f == RS_UI_CORE_STATSCREEN_SET_REDUCED_TEXTURES && !status_character)
            status_character = chars[rndi(NCHAR)];   // the C++ reads status_character without a test (its callers' guarantee)
        // interface_refresh_cur_screen reads screen_refresh_table[interface_cur_screen] without a range test (0..22 in the
        // game); the functions that reach it get a screen in range.
        if (f == RS_UI_CORE_INTERFACE_SET_SCREEN || f == RS_UI_CORE_INTERFACE_REFRESH_CUR_SCREEN || f == RS_UI_CORE_STATSCREEN_REFRESH_ANIM
            || f == RS_UI_CORE_STATSCREEN_SHOW_NEXT_MEMBER || f == RS_UI_CORE_STATSCREEN_SHOW_PREV_MEMBER)
            interface_cur_screen = rndi(23);
        // The message box's hit tests and the point test: the mouse on a button's or the rectangle's edge, often.
        fixed_metrics = false;
        if ((f == RS_UI_CORE_UI_MESSAGE_BOX_FRAME || f == RS_UI_CORE_UI_MESSAGE_BOX_HIT_TEST || f == RS_UI_CORE_UI_MESSAGE_BOX_UPDATE_BUTTONS
             || f == RS_UI_CORE_UI_MESSAGE_BOX_HANDLE_CLICK) && rndi(4)) {
            fixed_metrics = true;
            ui_message_box.button_count = 1 + rndi(3);
            int b = rndi(ui_message_box.button_count);
            int bx = (int)((float)(b + 1) / (ui_message_box.button_count + 1) * ui_message_box_size[resolution_index][0] + 0.5f) + ui_message_box.x;
            int by = ui_message_box_text_pos[resolution_index][1] + ui_message_box_text_size[resolution_index][1] + ui_message_box.y - 12;
            static const int dx[] = { -31, -30, -29, 0, 28, 29, 30 }, dy[] = { -1, 0, 5, 11, 12 };
            game_mouse_x = bx + dx[rndi(7)];
            game_mouse_y = by + dy[rndi(5)];
            ui_message_box.hover_button = rndi(3) ? b : rndi(4) - 1;
            if (rndi(2))
                ui_message_box_mouse_mode = 1;
            ui_message_box_flags |= 0x80000000u;
        }
        if (f == RS_UI_CORE_INTERFACE_FRAME && rndi(2))
            cur_level_index = 4;
        if (f == RS_UI_CORE_STATSCREEN_CLONE_INSTANCE)
            a.i[0] = rndi(19) - 1;
        a.f = rndi(6) ? rndf(-0.5f, 2.0f) : (rndi(2) ? 0.0f : rndf(-50, 50));
        a.s = rndi(5) ? names[rndi(8)] : NULL;
        rnd_text(longtext, rndi(3) ? 30 : 300);
        a.s2 = rndi(6) ? longtext : NULL;
        if (f != RS_UI_CORE_UI_CHOICE_POPUP_SHOW && f != RS_UI_CORE_UI_MESSAGE_BOX_SHOW && !a.s)
            a.s = names[0];
        if (f == RS_UI_CORE_UI_CHOICE_POPUP_SHOW || f == RS_UI_CORE_UI_MESSAGE_BOX_SHOW)
            { rnd_text(strpool[22], rndi(3) ? 20 : 79); a.s = rndi(4) ? strpool[22] : NULL; }
        rnd_text(args_t::textbuf, rndi(4) ? 14 : 70);
        a.text = args_t::textbuf;
        world_get(w0);
        case_seed = rnd();

        cur_log = &log_c; log_c.n = 0; call_no = 0;
        long long vc = run(f, false, a);
        world_get(wc);

        world_set(w0);
        cur_log = &log_r; log_r.n = 0; call_no = 0;
        long long vr = run(f, true, a);
        world_get(wr);

        calls[f]++;
        int wd = world_first_diff(wc, wr);
        bool same = vc == vr && log_c.n == log_r.n && !memcmp(log_c.v, log_r.v, sizeof(uint64_t) * log_c.n) && wd < 0;
        if (!same) {
            if (diffs[f] < 3) {
                int k = 0;
                while (k < log_c.n && k < log_r.n && log_c.v[k] == log_r.v[k])
                    k++;
                printf("  differs: %s case %ld: result %lld / %lld, log %d / %d (first difference at %d: %llx / %llx), world region %d\n",
                       fn_names[f], c, vc, vr, log_c.n, log_r.n, k, k < log_c.n ? (unsigned long long)log_c.v[k] : 0ull,
                       k < log_r.n ? (unsigned long long)log_r.v[k] : 0ull, wd);
            }
            diffs[f]++;
            total++;
        }
    }
    printf("ui_core difftest: %ld cases, seed %llu\n", cases, (unsigned long long)seed);
    for (int f = 0; f < RS_UI_CORE_FN_COUNT; f++)
        printf("  %-34s %8ld calls %8ld differences\n", fn_names[f], calls[f], diffs[f]);
    printf("events: line > 63 %llu, lights > 10 %llu\n", rs_ui_core_counters[RS_UI_CORE_EV_LINE_OVER],
           rs_ui_core_counters[RS_UI_CORE_EV_LIGHTS_OVER]);
    printf("ui_core difftest total: %ld differences\n", total);
    return total ? 1 : 0;
}
