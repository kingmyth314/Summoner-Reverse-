// The differential test of the Rust port's skill_spell module (2026-12-17, round 8; src/rust/notes/skill_spell.md):
// all 78 functions of game/new_skill.cpp (the Skills roll-out, screen 6) and game/new_spell.cpp (the Spells roll-out,
// screen 5) on random states, the C++ reference body (cpp_<name>, the units compiled with RUST_SKILL_SPELL) against the
// Rust export (rs_skill_spell_<name>), with stand-ins for every game function and member function the units and the
// glue's shims call. Each stand-in logs its call (an id and its arguments: numbers, float bits, string contents, an id
// for each character, item, door, container, colour and array pointer) and answers from a hash of the case seed and
// the call's position in the log, so two sides that make the same calls in the same order get the same answers and any
// other order shows. After each side the log, the return value and the world (both units' .bss, the targeting and pick
// globals, the item and container fields the functions write) are kept; the world is written back before the other
// side runs. Built and run by tools/rust-skill_spell-difftest.mjs. Not original code; no game files.
//
//   skill_spell-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed. The units' printf
// (the pick-lock trace) goes to the null device: the results are printed on a duplicate of the original stdout.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stddef.h>
#include <io.h>
#include "engine/rust/skill_spell_rust.h"
#include "vsdk/gr/gr.h"
#include "vsdk/os/key.h"
#include "vsdk/localize/localize.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_hud.h"
#include "summoner/interface/new_skill.h"
#include "summoner/interface/new_spell.h"
#include "summoner/gametarget.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/rendering/levelrender.h"
#include "engine/spells/spells.h"
#include "engine/ai/ai.h"
#include "engine/combat/combat.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"

// ---- The units' data (defined by the units) and the other units' data they read (defined here) ----------------------

extern int  skills_popup_count;
extern int  skills_popup_flags[16];
extern int  skills_list_count;
extern ui_button_state skills_buttons[49];
extern int  skills_page;
extern bool skills_popup_pending;
extern char *skills_popup_skills[16];
extern int  skills_group_count;
extern int  skills_groups[7];
extern int  skills_mouse_mode;
extern int  skills_pressed_button;
extern int  skills_hover_row;
extern int  skills_list[7];
extern bool skills_popup_enabled[16];
extern ui_button_state spells_buttons[49];
extern int  spells_list_count;
extern int  spells_mouse_mode;
extern int  spells_page;
extern bool spells_popup_pending;
extern int  spells_list[7];
extern int  spells_pressed_button;
extern int  spells_hover_row;

int game_flags;
int game_mouse_x, game_mouse_y;
unsigned int player_input[3];
int resolution_index;
int ui_hires;
const char *ui_bitmap_suffix_tga[2] = { "640.tga", "1024.tga" };
const char *ui_bitmap_suffix[2] = { "640", "1024" };
int path_interface;
char *localize_strings[1000];
const int hud_hot_button_size[3][2] = { { 30, 30 }, { 38, 37 }, { 48, 48 } };
int hud_target_mode;
int ui_pending_use_skill;
bool ui_pick_screen_override_on;
bool ui_pick_world_override_on;
vector3 ui_pick_world_override_pos;
float ui_pick_override_x, ui_pick_override_y;
void *world_interact_object;
void *world_hover_object;
Character *cur_character;
Character *cur_summon;
Player *summon_player;
Player *party_leader;
mp_player *mp_local_player;
bool All_summons;
bool Max_skills;
bool level_is_town;
gr::Mode gr_bitmap_wrap_mode(1, 2, 3, 3, 0, 3);
gr::Mode gr_string_mode(3, 2, 3, 3, 0, 3);
Color ui_color_highlight, ui_color_disabled, ui_color_text;
skill_info skill_table[MAX_SKILLS];
spell_info spells[MAX_SPELLS];
const int spell_group_skill[7] = { 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x21, 0x1b };
char **spell_descriptions[38];
char **spell_display_names[MAX_SPELLS];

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
static void call(int id) { lg(0x1000 + id); call_no++; }

// ---- The objects ----------------------------------------------------------------------------------------------------

#define NCHAR 4
alignas(16) static unsigned char char_mem[NCHAR][sizeof(Character) + 64];
alignas(16) static unsigned char info_mem[NCHAR][sizeof(char_info) + 64];
alignas(16) static unsigned char player_mem[2][sizeof(Player) + 64];
alignas(16) static unsigned char mp_mem[2][256];
alignas(16) static unsigned char item_mem[2][sizeof(item_info) + 64];
alignas(16) static unsigned char itype_mem[2][sizeof(ItemType) + 64];
alignas(16) static unsigned char door_mem[sizeof(door_info) + 64];
alignas(16) static unsigned char lobj_mem[sizeof(lobj) + 64];
alignas(16) static unsigned char box_mem[sizeof(container) + 64];
static skill_progression progression[24];
static char lobj_name[16];

static Character *CH(int i) { return (Character *)char_mem[i]; }
static uint64_t pid(const void *p)
{
    if (!p)
        return 0;
    for (int i = 0; i < NCHAR; i++)
        if (p == char_mem[i])
            return 0x100 + i;
    for (int i = 0; i < 2; i++) {
        if (p == player_mem[i]) return 0x200 + i;
        if (p == mp_mem[i]) return 0x210 + i;
        if (p == item_mem[i]) return 0x220 + i;
    }
    if (p == door_mem) return 0x300;
    if (p == lobj_mem) return 0x301;
    if (p == box_mem) return 0x302;
    if (p == &ui_color_highlight) return 0x401;
    if (p == &ui_color_disabled) return 0x402;
    if (p == &ui_color_text) return 0x403;
    return 0xbad;
}
static uint64_t ai_owner(const void *ai) { return pid((const unsigned char *)ai - offsetof(Character, ai)); }
static uint64_t combat_owner(const void *cb) { return pid((const unsigned char *)cb - offsetof(Character, combat)); }

// ---- The stand-ins ---------------------------------------------------------------------------------------------------

static const float scales[] = { 1.0f, 2.5f, 1.3333334f, 0.625f, 1.40625f, 0.7f, 1.6f, 2.0833333f, 0.0f, 3.1f };
// In the draw cases get_skill never answers -999999: skills_draw_list formats skill * 10 into an 8-byte buffer, and
// "-9999990" writes its NUL past the C++'s (the original's overflow; the Rust's buffer is larger: notes).
static bool no_huge_skill;
static float skill_value(int id)
{
    switch (ans_int(id, 6)) {
    case 0: return no_huge_skill ? -0.5f : -999999.0f;
    case 1: return 0.0f;
    case 2: return (float)ans_int(id + 1, 300) * 0.01f;
    case 3: return (float)ans_int(id + 1, 100) * 0.0137f;
    case 4: return 0.05f * (float)ans_int(id + 1, 40);
    default: return (float)ans_int(id + 1, 1000) * 0.00733f;
    }
}

float ui_get_scale() { call(1); return scales[ans_int(1, 10)]; }
bool progress_update(int flags) { call(2); lg(flags); return ans_bool(2, 50); }
int bm_load(const char *name, int path_id, int unk)
{
    call(3); lg(sh(name)); lg(path_id); lg(unk);
    return ans_bool(3, 10) ? -1 : ans_int(4, 2800);
}
void bm_get_dimensions(int bm, int *w, int *h)
{
    call(4); lg(bm);
    *w = ans_int(5, 2049) - 1;
    *h = ans_int(6, 2049) - 1;
}
bool point_in_rect(int px, int py, int x, int y, int w, int h)
{
    call(5); lg(px); lg(py); lg(x); lg(y); lg(w); lg(h);
    return px >= x && px < x + w && py >= y && py < y + h;
}
bool mouse_was_pressed(int button) { call(6); lg(button); return ans_bool(7, 40); }
bool mouse_is_down(int button) { call(7); lg(button); return ans_bool(8, 50); }
bool interface_input_ready() { call(8); return ans_bool(9, 50); }
void interface_set_screen(int id, void *arg)
{
    call(9); lg(id);
    if (!arg)
        lg(0x100);
    else if (id == 20)
        lg(pid(*(void **)arg));        // the assess target: a pointer to the character pointer
    else
        lg(*(unsigned char *)arg);     // inventory_init reads one byte
}
void interface_close_screen() { call(10); }
int game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    call(11); lg(handle); lg(fb(volume)); lg(fb(pan)); lg(unused); lg(group);
    return ans_int(10, 100);
}
void ui_tooltip_set(int x, int y, int w, int h, const char *text) { call(12); lg(x); lg(y); lg(w); lg(h); lg(sh(text)); }
int gr_get_font_height(int font) { call(13); lg(font); return ans_int(11, 40); }
void gr_get_string_size(int *out_w, int *out_h, const char *s, int len, int font)
{
    call(14); lg(sh(s)); lg(len); lg(font);
    *out_w = ans_int(12, 600);
    *out_h = ans_int(13, 40);
}
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode mode) { call(15); lg(x); lg(y); lg(sh(s)); lg(font); lg(mb(mode)); }
void ui_gr_get_clip(int *x, int *y, int *w, int *h)
{
    call(16);
    *x = ans_int(14, 100); *y = ans_int(15, 100); *w = ans_int(16, 1000); *h = ans_int(17, 800);
}
namespace gr {
void ui_set_clip(int x, int y, int w, int h) { call(17); lg(x); lg(y); lg(w); lg(h); }
}
int ui_gr_screen_width() { call(18); return 640 + ans_int(18, 1400); }
int ui_gr_screen_height() { call(19); return 480 + ans_int(19, 800); }
void gr_set_color(int r, int g, int b, int a) { call(20); lg(r); lg(g); lg(b); lg(a); }
void gr_set_color_ptr(Color *c) { call(21); lg(pid(c)); }
void ui_bitmap_scaled(int bm, int x, int y, gr::Mode mode) { call(22); lg(bm); lg(x); lg(y); lg(mb(mode)); }
char *localize_string_or_invalid(char **p)
{
    call(23); lg(p ? sh(*p) : 0x77);
    return p && *p ? *p : (char *)"INVALID";
}
void ClearFrameFlag5bd77c() { call(24); }
void ui_choice_popup_show(const char *title, int x, int y, int num, char **items, int a, int b, int c)
{
    call(25); lg(sh(title)); lg(x); lg(y); lg(num); lg(a);
    lg(b == (int)(intptr_t)skills_popup_flags ? 1 : 0xbad);
    lg(c == (int)(intptr_t)skills_popup_enabled ? 2 : 0xbad);
    lg(items == skills_popup_skills ? 3 : 0xbad);
    for (int i = 0; i < num && i < 16; i++)
        lg(sh(items[i]));
}
int ui_choice_popup_frame(int key)
{
    call(26); lg(key);
    static const int answers[] = { -1, -1, -2, -3, 0, 1, 2, 3, 5 };
    return answers[ans_int(20, 9)];
}
void ui_choice_popup_draw() { call(27); }
int party_count_active() { call(28); return ans_int(21, 5); }
int party_cycle(int forward) { call(29); lg(forward); return ans_int(22, 2); }
void hud_drag_icon_begin(int x, int y, int w, int h, int kind, int id) { call(30); lg(x); lg(y); lg(w); lg(h); lg(kind); lg(id); }
int skill_find_by_display_name(const char *name) { call(31); lg(sh(name)); return ans_int(23, 60) - 2; }
bool skill_is_summon(int skill) { call(32); lg(skill); return (skill >= 0x24 && skill < 0x34) ? ans_bool(24, 90) : ans_bool(24, 10); }
bool skill_has_flag8(int skill) { call(33); lg(skill); return ans_bool(25, 25); }
bool character_can_use_summon(int skill, Character *c) { call(34); lg(skill); lg(pid(c)); return ans_bool(26, 60); }
int spell_get_group(int spell) { call(35); lg(spell); return ans_int(27, 8) - 1; }
Player *player_from_handle(int handle) { call(36); lg(handle); return ans_bool(28, 10) ? NULL : (Player *)player_mem[0]; }
void player_start_skill_cooldown(Character *c, int skill) { call(37); lg(pid(c)); lg(skill); }
void ui_clear_pick_overrides() { call(38); ui_pick_screen_override_on = false; ui_pick_world_override_on = false; }
void world_pick_set_skill_filter(int skill) { call(39); lg(skill); }
void world_pick_clear_filter() { call(40); }
door_info *door_from_lobj(lobj *l) { call(41); lg(pid(l)); return ans_bool(29, 20) ? NULL : (door_info *)door_mem; }
char level_script_use(const char *name) { call(42); lg(sh(name)); return 0; }
void feedback_play(int species, int event, const vector3 *pos) { call(43); lg(species); lg(event); lg(pid((const unsigned char *)pos - offsetof(Character, pos))); }
void hud_show_message(const char *text) { call(44); lg(sh(text)); }
void object_open_pickup(obj *o) { call(45); lg(pid(o)); }

// The member functions.
float Character::get_skill(int skill) { call(50); lg(pid(this)); lg(skill); return skill_value(30); }
int Character::spell_on_cooldown(int spell) { call(51); lg(pid(this)); lg(spell); return ans_bool(31, 20); }
move_info *Character::find_move(int category, int id)
{
    call(52); lg(pid(this)); lg(category); lg(id);
    return ans_bool(32, 25) ? NULL : (move_info *)lobj_mem;
}
bool Character::has_status(int id) { call(53); lg(pid(this)); lg(id); return ans_bool(33, 20); }
void Character::add_ap(float delta) { call(54); lg(pid(this)); lg(fb(delta)); }
bool ai_state::is_mode(int mode, int sub) { call(55); lg(ai_owner(this)); lg(mode); lg(sub); return ans_bool(34, 25); }
bool ai_state::is_casting() { call(56); lg(ai_owner(this)); return ans_bool(35, 20); }
bool ai_state::is_attacking() { call(57); lg(ai_owner(this)); return ans_bool(36, 50); }
int ai_state::add_hide() { call(58); lg(ai_owner(this)); return ans_int(37, 2); }
int ai_state::add_sneak() { call(59); lg(ai_owner(this)); return ans_int(38, 2); }
int ai_state::add_skill_from_behind(Character *target, int priority) { call(60); lg(ai_owner(this)); lg(pid(target)); lg(priority); return 0; }
int ai_state::add_cast_at_target(int spell, Character *target, int priority)
{
    call(61); lg(ai_owner(this)); lg(spell); lg(pid(target)); lg(priority);
    return 0;
}
int ai_state::add_cast_at_point(int spell, vector3 *pos, int layer, int priority)
{
    call(62); lg(ai_owner(this)); lg(spell); lg((uint64_t)(uintptr_t)pos); lg(layer); lg(priority);
    return 0;
}
int ai_state::add_cast_spell(int spell, int priority) { call(63); lg(ai_owner(this)); lg(spell); lg(priority); return 0; }
void living_combat::set_38(int skill) { call(64); lg(combat_owner(this)); lg(skill); }
bool GameTimer::elapsed() { call(65); lg((uint64_t)((const unsigned char *)this - player_mem[0])); return ans_bool(39, 70); }
int savegame::get_flag(int level, const char *name) { call(66); lg(level); lg(sh(name)); return ans_bool(40, 50); }
void savegame::two_stage_get(bool *open, bool *locked, lobj *obj)
{
    call(67); lg(pid(obj));
    *open = ans_bool(41, 50);
    *locked = ans_bool(42, 50);
}
void savegame::two_stage_set(bool open, bool locked, lobj *obj) { call(68); lg(open); lg(locked); lg(pid(obj)); }

// ---- The public names: the C++ bodies (the glue's own are renamed by the tool) -----------------------------------------

void skills_load_bitmaps() { cpp_skills_load_bitmaps(); }
void skills_init() { cpp_skills_init(); }
int skills_count_in_group(int group) { return cpp_skills_count_in_group(group); }
void skills_update_species_tab() { cpp_skills_update_species_tab(); }
void skills_count_page() { cpp_skills_count_page(); }
void skills_set_page(int page) { cpp_skills_set_page(page); }
void skills_select_first_page() { cpp_skills_select_first_page(); }
void skills_leave() { cpp_skills_leave(); }
int skills_frame(int key) { return cpp_skills_frame(key); }
void skills_update_member_buttons() { cpp_skills_update_member_buttons(); }
int skills_handle_click(int key) { return cpp_skills_handle_click(key); }
bool skills_row_hit_icon(int row) { return cpp_skills_row_hit_icon(row); }
bool skills_row_hit_text(int row) { return cpp_skills_row_hit_text(row); }
void skills_category_tooltip(int button) { cpp_skills_category_tooltip(button); }
void skills_show_tooltip(int row, bool icon) { cpp_skills_show_tooltip(row, icon); }
void skills_update_buttons() { cpp_skills_update_buttons(); }
void skills_button_action(int button) { cpp_skills_button_action(button); }
void skills_goto_spells() { cpp_skills_goto_spells(); }
void skills_page0() { cpp_skills_page0(); }
void skills_page1() { cpp_skills_page1(); }
void skills_page2() { cpp_skills_page2(); }
void skills_page3() { cpp_skills_page3(); }
void skills_page4() { cpp_skills_page4(); }
void skills_page5() { cpp_skills_page5(); }
void skills_handle_mouse() { cpp_skills_handle_mouse(); }
void skills_build_summon_menu() { cpp_skills_build_summon_menu(); }
void skills_build_aimed_attack_menu() { cpp_skills_build_aimed_attack_menu(); }
bool skills_row_hit(int row) { return cpp_skills_row_hit(row); }
void skills_release_drag() { cpp_skills_release_drag(); }
int skills_summon_popup_frame(int key) { return cpp_skills_summon_popup_frame(key); }
int skills_aimed_attack_popup_frame(int key) { return cpp_skills_aimed_attack_popup_frame(key); }
void skills_draw() { cpp_skills_draw(); }
void skills_draw_list() { cpp_skills_draw_list(); }
void skills_refresh_for_character() { cpp_skills_refresh_for_character(); }
int skills_get_panel_width() { return cpp_skills_get_panel_width(); }
bool skills_mouse_in_panel(int x, int y) { return cpp_skills_mouse_in_panel(x, y); }
bool skill_is_usable(int skill, Character *c) { return cpp_skill_is_usable(skill, c); }
bool skill_is_available(int skill, Character *c) { return cpp_skill_is_available(skill, c); }
bool character_use_skill(int skill, void *target, Character *user) { return cpp_character_use_skill(skill, target, user); }
void spells_load_bitmaps() { cpp_spells_load_bitmaps(); }
void spells_init() { cpp_spells_init(); }
void spells_leave() { cpp_spells_leave(); }
void spells_update_species_tab() { cpp_spells_update_species_tab(); }
void spells_count_page() { cpp_spells_count_page(); }
void spells_set_page(int page) { cpp_spells_set_page(page); }
void spells_select_first_page() { cpp_spells_select_first_page(); }
int spells_frame(int key) { return cpp_spells_frame(key); }
void spells_update_member_buttons() { cpp_spells_update_member_buttons(); }
int spells_handle_click(int key) { return cpp_spells_handle_click(key); }
bool spells_row_hit_icon(int row) { return cpp_spells_row_hit_icon(row); }
bool spells_row_hit_text(int row) { return cpp_spells_row_hit_text(row); }
void spells_category_tooltip(int button) { cpp_spells_category_tooltip(button); }
void spells_show_tooltip(int row, bool icon) { cpp_spells_show_tooltip(row, icon); }
void spells_update_buttons() { cpp_spells_update_buttons(); }
void spells_button_action(int button) { cpp_spells_button_action(button); }
void spells_goto_skills() { cpp_spells_goto_skills(); }
void ui_party_prev() { cpp_ui_party_prev(); }
void ui_party_next() { cpp_ui_party_next(); }
void spells_page0() { cpp_spells_page0(); }
void spells_page1() { cpp_spells_page1(); }
void spells_page2() { cpp_spells_page2(); }
void spells_page3() { cpp_spells_page3(); }
void spells_page4() { cpp_spells_page4(); }
void spells_page5() { cpp_spells_page5(); }
void spells_handle_mouse() { cpp_spells_handle_mouse(); }
bool spells_row_hit(int row) { return cpp_spells_row_hit(row); }
void spells_release_drag() { cpp_spells_release_drag(); }
void spells_draw() { cpp_spells_draw(); }
void spells_draw_list() { cpp_spells_draw_list(); }
void spells_refresh_for_character() { cpp_spells_refresh_for_character(); }
int spells_get_panel_width() { return cpp_spells_get_panel_width(); }
bool spells_mouse_in_panel(int x, int y) { return cpp_spells_mouse_in_panel(x, y); }
bool character_can_cast_now(Character *c) { return cpp_character_can_cast_now(c); }
bool spell_is_usable(int spell, Character *c, bool ignore_cost) { return cpp_spell_is_usable(spell, c, ignore_cost); }
int spells_count_in_group(int group) { return cpp_spells_count_in_group(group); }
void character_cast_spell(int spell, Character *c) { cpp_character_cast_spell(spell, c); }
void character_use_skill_on(int spell, Character *target, int priority, Character *user) { cpp_character_use_skill_on(spell, target, priority, user); }
void character_cast_at_point(int spell, vector3 *pos, int layer, int priority, Character *c) { cpp_character_cast_at_point(spell, pos, layer, priority, c); }

// ---- The world ------------------------------------------------------------------------------------------------------

struct world_t {
    int popup_count, popup_flags[16], list_count, page, group_count, groups[7], mode, pressed, hover, list[7];
    bool popup_pending, popup_enabled[16];
    char *popup_skills[16];
    ui_button_state buttons[49];
    int icon_bms[56][4];
    ui_button_state sbuttons[49];
    int slist_count, smode, spage, slist[7], spressed, shover;
    bool spending;
    int sicon_bms[38][4];
    int hud_target_mode, pending_use_skill;
    bool screen_on, world_on;
    float pos[3], ox, oy;
    unsigned short itype_flags[2];
    float box_lock;
};
static void world_get(world_t *w)
{
    memset(w, 0, sizeof *w);
    w->popup_count = skills_popup_count;
    memcpy(w->popup_flags, skills_popup_flags, sizeof w->popup_flags);
    w->list_count = skills_list_count;
    w->page = skills_page;
    w->group_count = skills_group_count;
    memcpy(w->groups, skills_groups, sizeof w->groups);
    w->mode = skills_mouse_mode;
    w->pressed = skills_pressed_button;
    w->hover = skills_hover_row;
    memcpy(w->list, skills_list, sizeof w->list);
    w->popup_pending = skills_popup_pending;
    memcpy(w->popup_enabled, skills_popup_enabled, sizeof w->popup_enabled);
    memcpy(w->popup_skills, skills_popup_skills, sizeof w->popup_skills);
    memcpy(w->buttons, skills_buttons, sizeof w->buttons);
    memcpy(w->icon_bms, skills_icon_bms, sizeof w->icon_bms);
    memcpy(w->sbuttons, spells_buttons, sizeof w->sbuttons);
    w->slist_count = spells_list_count;
    w->smode = spells_mouse_mode;
    w->spage = spells_page;
    memcpy(w->slist, spells_list, sizeof w->slist);
    w->spressed = spells_pressed_button;
    w->shover = spells_hover_row;
    w->spending = spells_popup_pending;
    memcpy(w->sicon_bms, spells_icon_bms, sizeof w->sicon_bms);
    w->hud_target_mode = hud_target_mode;
    w->pending_use_skill = ui_pending_use_skill;
    w->screen_on = ui_pick_screen_override_on;
    w->world_on = ui_pick_world_override_on;
    memcpy(w->pos, &ui_pick_world_override_pos, sizeof w->pos);
    w->ox = ui_pick_override_x;
    w->oy = ui_pick_override_y;
    for (int i = 0; i < 2; i++)
        w->itype_flags[i] = ((ItemType *)itype_mem[i])->flags;
    w->box_lock = ((container *)box_mem)->lock;
}
static void world_set(const world_t *w)
{
    skills_popup_count = w->popup_count;
    memcpy(skills_popup_flags, w->popup_flags, sizeof w->popup_flags);
    skills_list_count = w->list_count;
    skills_page = w->page;
    skills_group_count = w->group_count;
    memcpy(skills_groups, w->groups, sizeof w->groups);
    skills_mouse_mode = w->mode;
    skills_pressed_button = w->pressed;
    skills_hover_row = w->hover;
    memcpy(skills_list, w->list, sizeof w->list);
    skills_popup_pending = w->popup_pending;
    memcpy(skills_popup_enabled, w->popup_enabled, sizeof w->popup_enabled);
    memcpy(skills_popup_skills, w->popup_skills, sizeof w->popup_skills);
    memcpy(skills_buttons, w->buttons, sizeof w->buttons);
    memcpy(skills_icon_bms, w->icon_bms, sizeof w->icon_bms);
    memcpy(spells_buttons, w->sbuttons, sizeof w->sbuttons);
    spells_list_count = w->slist_count;
    spells_mouse_mode = w->smode;
    spells_page = w->spage;
    memcpy(spells_list, w->slist, sizeof w->slist);
    spells_pressed_button = w->spressed;
    spells_hover_row = w->shover;
    spells_popup_pending = w->spending;
    memcpy(spells_icon_bms, w->sicon_bms, sizeof w->sicon_bms);
    hud_target_mode = w->hud_target_mode;
    ui_pending_use_skill = w->pending_use_skill;
    ui_pick_screen_override_on = w->screen_on;
    ui_pick_world_override_on = w->world_on;
    memcpy(&ui_pick_world_override_pos, w->pos, sizeof w->pos);
    ui_pick_override_x = w->ox;
    ui_pick_override_y = w->oy;
    for (int i = 0; i < 2; i++)
        ((ItemType *)itype_mem[i])->flags = w->itype_flags[i];
    ((container *)box_mem)->lock = w->box_lock;
}

static char strings[1000][24];

static uint64_t rng;
static uint64_t rnd() { rng = mix(rng + 0x9e3779b97f4a7c15ull); return rng; }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }
static float rndf(int n, float step) { return (float)rndi(n) * step; }

static const int keys[] = { 0, 0, 0, KEY_ESC, KEY_S, KEY_C, KEY_I, KEY_R, 0x02, 0x10, 0x3b, 0xd2, 0x1c };
static const int species[] = { 0, 1, 2, 3, 4, 0x90, 0xb0, 0xa4, 0xc0, 0xcb, 0xca, 0xcc, 0xb9, 9, 0xcd, 0xce, 5, 0x91, 0xcf, 200 };

static void random_buttons(ui_button_state *b)
{
    for (int i = 0; i < 49; i++, b++) {
        b->flags = rndi(8);
        b->bitmap = rndi(2801) - 1;
        b->x = rndi(700) - 50;
        b->y = rndi(600) - 50;
        b->w = rndi(120);
        b->h = rndi(80);
    }
}

static void random_character(int i)
{
    Character *c = CH(i);
    char_info *info = (char_info *)info_mem[i];
    info->species = species[rndi(20)];
    info->level = rndi(40) - 2;
    c->info = info;
    c->flags = (unsigned)rnd() & 0x10fffu;
    if (rndi(2))
        c->flags &= ~0x100u;
    c->ap = (short)(rndi(30) - 2);
    c->level = (short)rndi(25);
    c->handle = rndi(100000);
    c->obj_flags = (unsigned)rndi(4);
    c->type = rndi(3) ? 7 : rndi(10);
    c->equipment[5] = rndi(4) ? (item_info *)item_mem[rndi(2)] : NULL;
    c->pos.x = rndf(1000, 0.37f);
    c->pos.y = rndf(1000, -0.21f);
    c->pos.z = rndf(1000, 0.11f);
}

static void random_world(int f)
{
    // The tables.
    for (int s = 0; s < MAX_SKILLS; s++) {
        skill_info *k = &skill_table[s];
        k->group = rndi(8) - 1;
        k->flags = (unsigned)rndi(32);
        k->ap_cost = rndi(12) - 1;
        k->spell = rndi(MAX_SPELLS);
        k->name = &localize_strings[100 + rndi(50)];
        k->display_name = &localize_strings[150 + rndi(50)];
        k->description = &localize_strings[200 + rndi(50)];
        k->use_description = &localize_strings[250 + rndi(50)];
    }
    for (int s = 0; s < MAX_SPELLS; s++) {
        spell_info *p = &spells[s];
        p->spell_class = rndi(8) - 1;
        p->variation = rndi(200);
        p->cost = rndf(30, 1.0f) - 1.0f;
        p->skill = rndf(300, 0.01f);
        p->flags = (unsigned)rndi(8);
        p->target_radius = rndi(3) ? 0.0f : rndf(100, 0.25f);
        spell_display_names[s] = &localize_strings[300 + rndi(50)];
    }
    for (int s = 0; s < 38; s++)
        spell_descriptions[s] = &localize_strings[350 + rndi(50)];
    for (int k = 100; k < 400; k++)
        localize_strings[k] = rndi(30) ? strings[k] : (rndi(2) ? NULL : (char *)"");
    for (int k = 720; k < 734; k++)
        localize_strings[k] = rndi(20) ? strings[k] : (char *)"";

    // The units' state.
    random_buttons(skills_buttons);
    random_buttons(spells_buttons);
    for (int i = 0; i < 56; i++)
        for (int j = 0; j < 4; j++)
            skills_icon_bms[i][j] = rndi(2801) - 1;
    for (int i = 0; i < 38; i++)
        for (int j = 0; j < 4; j++)
            spells_icon_bms[i][j] = rndi(2801) - 1;
    skills_list_count = rndi(8);
    skills_group_count = rndi(8);
    if (skills_list_count + skills_group_count > 7 && rndi(2))
        skills_group_count = 7 - skills_list_count;
    for (int i = 0; i < 7; i++) {
        skills_list[i] = rndi(10) ? rndi(56) : (rndi(2) ? 0x11 : 0x1b);
        skills_groups[i] = rndi(56);
        spells_list[i] = rndi(38);
    }
    static const int some_skills[] = { 0x11, 0x14, 0x15, 0x1b, 0x34, 0x0d, 0x16, 0x17, 0x12, 0x13 };
    if (rndi(2))
        skills_list[rndi(7)] = some_skills[rndi(10)];
    skills_page = rndi(8) - 1;
    skills_mouse_mode = rndi(7) - (rndi(10) == 0 ? 1 : 0);
    static const int pressed[] = { -1, 17, 19, 21, 24, 27, 30, 33, 36, 39, 47, 0, 5, 49 };
    skills_pressed_button = pressed[rndi(14)];      // never 48 (its +1 record would be past the array)
    skills_hover_row = rndi(skills_list_count + skills_group_count + 2) - 1;
    skills_popup_pending = rndi(2);
    skills_popup_count = rndi(17);
    for (int i = 0; i < 16; i++) {
        skills_popup_flags[i] = rndi(1000);
        skills_popup_enabled[i] = rndi(2);
        skills_popup_skills[i] = strings[500 + rndi(20)];
    }
    spells_list_count = rndi(8);
    spells_page = rndi(8) - 1;
    spells_mouse_mode = rndi(5) - (rndi(10) == 0 ? 1 : 0);
    spells_pressed_button = pressed[rndi(14)];
    spells_hover_row = rndi(spells_list_count + 3) - 1;
    spells_popup_pending = rndi(2);

    // The world.
    for (int i = 0; i < NCHAR; i++)
        random_character(i);
    cur_character = CH(0);
    cur_summon = rndi(3) ? NULL : CH(1 + rndi(2));
    summon_player = rndi(2) ? NULL : (Player *)player_mem[1];
    mp_local_player = rndi(2) ? (mp_player *)mp_mem[0] : (mp_player *)mp_mem[1];
    ((Player *)player_mem[1])->mp_owner = rndi(2) ? (mp_player *)mp_mem[0] : (mp_player *)mp_mem[1];
    party_leader = (Player *)player_mem[0];
    party_leader->num_progression = rndi(20);
    party_leader->progression = progression;
    for (int i = 0; i < 24; i++) {
        progression[i].skill = rndi(56);
        progression[i].level = rndi(25);
        progression[i].value = rndi(100);
    }
    for (int i = 0; i < 2; i++) {
        ItemType *t = (ItemType *)itype_mem[i];
        t->value = rndi(4) ? rndi(100000) : rndi(100);
        t->flags = (unsigned short)rndi(4);
        t->weapon_class = rndi(3) ? 8 : rndi(12);
        ((item_info *)item_mem[i])->type = t;
    }
    ((door_info *)door_mem)->lock = rndi(4) ? rndf(40, 0.05f) : 0.0f;
    ((lobj *)lobj_mem)->name = lobj_name;
    ((container *)box_mem)->lock = rndi(4) ? rndf(40, 0.05f) : 0.0f;
    switch (rndi(3)) {
    case 0: world_interact_object = lobj_mem; world_hover_object = rndi(2) ? box_mem : NULL; break;
    case 1: world_interact_object = NULL; world_hover_object = box_mem; break;
    default: world_interact_object = NULL; world_hover_object = NULL; break;
    }
    game_flags = (int)(rnd() & 0x800f);
    All_summons = rndi(4) == 0;
    Max_skills = rndi(4) == 0;
    level_is_town = rndi(4) == 0;
    resolution_index = rndi(3);
    ui_hires = rndi(2);
    path_interface = rndi(40);
    player_input[0] = rndi(5) == 0 ? 0x10 : (unsigned)rndi(16) & ~0x10u;
    hud_target_mode = rndi(4) - 1;
    ui_pending_use_skill = rndi(5) ? -1 : rndi(MAX_SPELLS);
    ui_pick_screen_override_on = rndi(2);
    ui_pick_world_override_on = rndi(2);
    ui_pick_override_x = rndf(100, 0.5f);
    ui_pick_override_y = rndf(100, 0.5f);
    uint32_t m = (uint32_t)rnd();
    memcpy(&gr_bitmap_wrap_mode, &m, 4);
    m = (uint32_t)rnd();
    memcpy(&gr_string_mode, &m, 4);

    // The mouse: over a row (skills or spells layout), over a button, or anywhere.
    static const int sk_pos[3][2] = { { 27, 171 }, { 34, 214 }, { 43, 274 } }, sp_pos[3][2] = { { 84, 171 }, { 105, 214 }, { 134, 274 } };
    static const int row_h[3] = { 34, 40, 40 };
    int r = resolution_index;
    switch (rndi(4)) {
    case 0:
        game_mouse_x = sk_pos[r][0] + rndi(450) - 5;
        game_mouse_y = sk_pos[r][1] + row_h[r] * rndi(8) + rndi(row_h[r]) - 2;
        break;
    case 1:
        game_mouse_x = sp_pos[r][0] + rndi(450) - 5;
        game_mouse_y = sp_pos[r][1] + row_h[r] * rndi(8) + rndi(row_h[r]) - 2;
        break;
    case 2: {
        ui_button_state *b = rndi(2) ? &skills_buttons[rndi(49)] : &spells_buttons[rndi(49)];
        game_mouse_x = b->x + rndi(b->w + 1);
        game_mouse_y = b->y + rndi(b->h + 1);
        break;
    }
    default:
        game_mouse_x = rndi(800) - 50;
        game_mouse_y = rndi(700) - 50;
        break;
    }

    // NULL cur_character only where the functions test it (or never reach a read through it).
    switch (f) {
    case RS_SKILL_SPELL_SKILLS_COUNT_IN_GROUP: case RS_SKILL_SPELL_SKILLS_UPDATE_SPECIES_TAB:
    case RS_SKILL_SPELL_SKILLS_SELECT_FIRST_PAGE: case RS_SKILL_SPELL_SKILLS_COUNT_PAGE: case RS_SKILL_SPELL_SKILLS_INIT:
    case RS_SKILL_SPELL_SKILLS_REFRESH_FOR_CHARACTER: case RS_SKILL_SPELL_SPELLS_COUNT_IN_GROUP:
    case RS_SKILL_SPELL_SPELLS_UPDATE_SPECIES_TAB: case RS_SKILL_SPELL_SPELLS_SELECT_FIRST_PAGE:
    case RS_SKILL_SPELL_SPELLS_COUNT_PAGE: case RS_SKILL_SPELL_SPELLS_INIT: case RS_SKILL_SPELL_SPELLS_REFRESH_FOR_CHARACTER:
    case RS_SKILL_SPELL_CHARACTER_USE_SKILL_ON: case RS_SKILL_SPELL_CHARACTER_CAST_AT_POINT:
        if (rndi(6) == 0)
            cur_character = NULL;
        break;
    }
}

enum { F_COUNT = RS_SKILL_SPELL_COUNT };
static const char *const fn_names[F_COUNT] = {
    "skills_load_bitmaps", "skills_init", "skills_count_in_group", "skills_update_species_tab", "skills_count_page",
    "skills_set_page", "skills_select_first_page", "skills_leave", "skills_frame", "skills_update_member_buttons",
    "skills_handle_click", "skills_row_hit_icon", "skills_row_hit_text", "skills_category_tooltip", "skills_show_tooltip",
    "skills_update_buttons", "skills_button_action", "skills_goto_spells", "skills_page0", "skills_page1", "skills_page2",
    "skills_page3", "skills_page4", "skills_page5", "skills_handle_mouse", "skills_build_summon_menu",
    "skills_build_aimed_attack_menu", "skills_row_hit", "skills_release_drag", "skills_summon_popup_frame",
    "skills_aimed_attack_popup_frame", "skills_draw", "skills_draw_list", "skills_refresh_for_character",
    "skills_get_panel_width", "skills_mouse_in_panel", "skill_is_usable", "skill_is_available", "character_use_skill",
    "spells_load_bitmaps", "spells_init", "spells_leave", "spells_update_species_tab", "spells_count_page",
    "spells_set_page", "spells_select_first_page", "spells_frame", "spells_update_member_buttons", "spells_handle_click",
    "spells_row_hit_icon", "spells_row_hit_text", "spells_category_tooltip", "spells_show_tooltip",
    "spells_update_buttons", "spells_button_action", "spells_goto_skills", "ui_party_prev", "ui_party_next",
    "spells_page0", "spells_page1", "spells_page2", "spells_page3", "spells_page4", "spells_page5", "spells_handle_mouse",
    "spells_row_hit", "spells_release_drag", "spells_draw", "spells_draw_list", "spells_refresh_for_character",
    "spells_get_panel_width", "spells_mouse_in_panel", "character_can_cast_now", "spell_is_usable",
    "spells_count_in_group", "character_cast_spell", "character_use_skill_on", "character_cast_at_point",
};

static vector3 point_arg;

// One side of a call: returns the function's int result (0 for void).
static long long run(int f, bool rust, int a, int b, int c)
{
#define V(id, name, ...) case RS_SKILL_SPELL_##id: rust ? rs_skill_spell_##name(__VA_ARGS__) : cpp_##name(__VA_ARGS__); return 0;
#define R(id, name, ...) case RS_SKILL_SPELL_##id: return rust ? rs_skill_spell_##name(__VA_ARGS__) : cpp_##name(__VA_ARGS__);
    Character *ca = a < 0 ? NULL : CH(a % NCHAR);
    Character *cb = b < 0 ? NULL : CH(b % NCHAR);
    switch (f) {
    V(SKILLS_LOAD_BITMAPS, skills_load_bitmaps)
    V(SKILLS_INIT, skills_init)
    R(SKILLS_COUNT_IN_GROUP, skills_count_in_group, c)
    V(SKILLS_UPDATE_SPECIES_TAB, skills_update_species_tab)
    V(SKILLS_COUNT_PAGE, skills_count_page)
    V(SKILLS_SET_PAGE, skills_set_page, c)
    V(SKILLS_SELECT_FIRST_PAGE, skills_select_first_page)
    V(SKILLS_LEAVE, skills_leave)
    R(SKILLS_FRAME, skills_frame, c)
    V(SKILLS_UPDATE_MEMBER_BUTTONS, skills_update_member_buttons)
    R(SKILLS_HANDLE_CLICK, skills_handle_click, c)
    R(SKILLS_ROW_HIT_ICON, skills_row_hit_icon, c)
    R(SKILLS_ROW_HIT_TEXT, skills_row_hit_text, c)
    V(SKILLS_CATEGORY_TOOLTIP, skills_category_tooltip, c)
    V(SKILLS_SHOW_TOOLTIP, skills_show_tooltip, c, a & 1)
    V(SKILLS_UPDATE_BUTTONS, skills_update_buttons)
    V(SKILLS_BUTTON_ACTION, skills_button_action, c)
    V(SKILLS_GOTO_SPELLS, skills_goto_spells)
    V(SKILLS_PAGE0, skills_page0)
    V(SKILLS_PAGE1, skills_page1)
    V(SKILLS_PAGE2, skills_page2)
    V(SKILLS_PAGE3, skills_page3)
    V(SKILLS_PAGE4, skills_page4)
    V(SKILLS_PAGE5, skills_page5)
    V(SKILLS_HANDLE_MOUSE, skills_handle_mouse)
    V(SKILLS_BUILD_SUMMON_MENU, skills_build_summon_menu)
    V(SKILLS_BUILD_AIMED_ATTACK_MENU, skills_build_aimed_attack_menu)
    R(SKILLS_ROW_HIT, skills_row_hit, c)
    V(SKILLS_RELEASE_DRAG, skills_release_drag)
    R(SKILLS_SUMMON_POPUP_FRAME, skills_summon_popup_frame, c)
    R(SKILLS_AIMED_ATTACK_POPUP_FRAME, skills_aimed_attack_popup_frame, c)
    V(SKILLS_DRAW, skills_draw)
    V(SKILLS_DRAW_LIST, skills_draw_list)
    V(SKILLS_REFRESH_FOR_CHARACTER, skills_refresh_for_character)
    R(SKILLS_GET_PANEL_WIDTH, skills_get_panel_width)
    R(SKILLS_MOUSE_IN_PANEL, skills_mouse_in_panel, a, b)
    R(SKILL_IS_USABLE, skill_is_usable, c, ca)
    R(SKILL_IS_AVAILABLE, skill_is_available, c, ca)
    // The target: an item for appraise (it reads the item's type), else an item or a character.
    R(CHARACTER_USE_SKILL, character_use_skill, c,
      b < 0 ? NULL : (c == 0x14 || (b & 1)) ? (void *)item_mem[b & 1] : (void *)CH(1 + b % 3), ca)
    V(SPELLS_LOAD_BITMAPS, spells_load_bitmaps)
    V(SPELLS_INIT, spells_init)
    V(SPELLS_LEAVE, spells_leave)
    V(SPELLS_UPDATE_SPECIES_TAB, spells_update_species_tab)
    V(SPELLS_COUNT_PAGE, spells_count_page)
    V(SPELLS_SET_PAGE, spells_set_page, c)
    V(SPELLS_SELECT_FIRST_PAGE, spells_select_first_page)
    R(SPELLS_FRAME, spells_frame, c)
    V(SPELLS_UPDATE_MEMBER_BUTTONS, spells_update_member_buttons)
    R(SPELLS_HANDLE_CLICK, spells_handle_click, c)
    R(SPELLS_ROW_HIT_ICON, spells_row_hit_icon, c)
    R(SPELLS_ROW_HIT_TEXT, spells_row_hit_text, c)
    V(SPELLS_CATEGORY_TOOLTIP, spells_category_tooltip, c)
    V(SPELLS_SHOW_TOOLTIP, spells_show_tooltip, c, a & 1)
    V(SPELLS_UPDATE_BUTTONS, spells_update_buttons)
    V(SPELLS_BUTTON_ACTION, spells_button_action, c)
    V(SPELLS_GOTO_SKILLS, spells_goto_skills)
    V(UI_PARTY_PREV, ui_party_prev)
    V(UI_PARTY_NEXT, ui_party_next)
    V(SPELLS_PAGE0, spells_page0)
    V(SPELLS_PAGE1, spells_page1)
    V(SPELLS_PAGE2, spells_page2)
    V(SPELLS_PAGE3, spells_page3)
    V(SPELLS_PAGE4, spells_page4)
    V(SPELLS_PAGE5, spells_page5)
    V(SPELLS_HANDLE_MOUSE, spells_handle_mouse)
    R(SPELLS_ROW_HIT, spells_row_hit, c)
    V(SPELLS_RELEASE_DRAG, spells_release_drag)
    V(SPELLS_DRAW, spells_draw)
    V(SPELLS_DRAW_LIST, spells_draw_list)
    V(SPELLS_REFRESH_FOR_CHARACTER, spells_refresh_for_character)
    R(SPELLS_GET_PANEL_WIDTH, spells_get_panel_width)
    R(SPELLS_MOUSE_IN_PANEL, spells_mouse_in_panel, a, b)
    R(CHARACTER_CAN_CAST_NOW, character_can_cast_now, ca)
    R(SPELL_IS_USABLE, spell_is_usable, c, ca, (b & 1) != 0)
    R(SPELLS_COUNT_IN_GROUP, spells_count_in_group, c)
    V(CHARACTER_CAST_SPELL, character_cast_spell, c, ca)
    V(CHARACTER_USE_SKILL_ON, character_use_skill_on, a < 0 ? 0x45 + (c % 3) : c, cb, b & 0xffff, ca)
    V(CHARACTER_CAST_AT_POINT, character_cast_at_point, c, &point_arg, b & 7, a, ca)
    }
#undef V
#undef R
    return 0;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    // The results go to a copy of stdout; the units' own printf (the pick-lock trace) to the null device.
    FILE *out = fdopen(_dup(1), "w");
    freopen("NUL", "w", stdout);
    for (int i = 0; i < 1000; i++) {
        snprintf(strings[i], sizeof strings[i], "str%d", i);
        localize_strings[i] = strings[i];
    }
    strcpy(lobj_name, "door7");

    static log_t log_c, log_r;
    long calls[F_COUNT] = { 0 }, diffs[F_COUNT] = { 0 };
    long total = 0;
    rng = seed * 0x2545f4914f6cdd1dull + 1;
    for (long cs = 0; cs < cases; cs++) {
        int f = (int)(cs % F_COUNT);
        random_world(f);
        int a = rndi(5) - 1, b = rndi(9) - 1, c;
        switch (f) {
        case RS_SKILL_SPELL_SKILLS_FRAME: case RS_SKILL_SPELL_SKILLS_HANDLE_CLICK: case RS_SKILL_SPELL_SPELLS_FRAME:
        case RS_SKILL_SPELL_SPELLS_HANDLE_CLICK: case RS_SKILL_SPELL_SKILLS_SUMMON_POPUP_FRAME:
        case RS_SKILL_SPELL_SKILLS_AIMED_ATTACK_POPUP_FRAME:
            c = keys[rndi((int)(sizeof keys / sizeof keys[0]))];
            break;
        case RS_SKILL_SPELL_SKILLS_BUTTON_ACTION: case RS_SKILL_SPELL_SPELLS_BUTTON_ACTION:
        case RS_SKILL_SPELL_SKILLS_CATEGORY_TOOLTIP: case RS_SKILL_SPELL_SPELLS_CATEGORY_TOOLTIP:
            c = rndi(51) - 1;
            break;
        case RS_SKILL_SPELL_SKILLS_COUNT_IN_GROUP: case RS_SKILL_SPELL_SPELLS_COUNT_IN_GROUP:
        case RS_SKILL_SPELL_SKILLS_SET_PAGE: case RS_SKILL_SPELL_SPELLS_SET_PAGE:
            c = rndi(9) - 1;
            break;
        case RS_SKILL_SPELL_SKILLS_ROW_HIT_ICON: case RS_SKILL_SPELL_SKILLS_ROW_HIT_TEXT: case RS_SKILL_SPELL_SKILLS_ROW_HIT:
        case RS_SKILL_SPELL_SKILLS_SHOW_TOOLTIP:
            c = rndi(skills_list_count + skills_group_count + 1) - (f == RS_SKILL_SPELL_SKILLS_SHOW_TOOLTIP ? 0 : 1);
            if (f == RS_SKILL_SPELL_SKILLS_SHOW_TOOLTIP && c >= skills_list_count + skills_group_count)
                c = skills_list_count + skills_group_count - 1;
            if (c < 0 && f == RS_SKILL_SPELL_SKILLS_SHOW_TOOLTIP)
                c = 0;
            break;
        case RS_SKILL_SPELL_SPELLS_ROW_HIT_ICON: case RS_SKILL_SPELL_SPELLS_ROW_HIT_TEXT: case RS_SKILL_SPELL_SPELLS_ROW_HIT:
            c = rndi(spells_list_count + 3) - 1;
            break;
        case RS_SKILL_SPELL_SPELLS_SHOW_TOOLTIP:
            c = rndi(7);
            break;
        case RS_SKILL_SPELL_SKILL_IS_USABLE: case RS_SKILL_SPELL_SKILL_IS_AVAILABLE: case RS_SKILL_SPELL_CHARACTER_USE_SKILL: {
            static const int sk[] = { 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x1b, 0x24, 0x2a, 0x33,
                                      0x34, 0x35, 0x36, 0x37, 0x03, 0x1c, 0x05 };
            c = rndi(3) ? sk[rndi(22)] : rndi(56);
            break;
        }
        case RS_SKILL_SPELL_SPELL_IS_USABLE: case RS_SKILL_SPELL_CHARACTER_CAST_SPELL:
            c = rndi(38);
            break;
        case RS_SKILL_SPELL_CHARACTER_USE_SKILL_ON: {
            static const int sp[] = { 0x45, 0x46, 0x36, 0x10, 0x00 };
            c = sp[rndi(5)];
            break;
        }
        case RS_SKILL_SPELL_SKILLS_MOUSE_IN_PANEL: case RS_SKILL_SPELL_SPELLS_MOUSE_IN_PANEL: {
            ui_button_state *p = f == RS_SKILL_SPELL_SKILLS_MOUSE_IN_PANEL ? &skills_buttons[0] : &spells_buttons[0];
            a = p->x + rndi(p->w + 3) - 1;
            b = p->y + rndi(p->h + 3) - 1;
            c = 0;
            break;
        }
        default:
            c = rndi(1000);
            break;
        }
        point_arg.x = rndf(100, 1.5f);
        no_huge_skill = f == RS_SKILL_SPELL_SKILLS_DRAW || f == RS_SKILL_SPELL_SKILLS_DRAW_LIST;
        world_t w0, wc, wr;
        world_get(&w0);
        case_seed = rnd();
        if (argc > 3 && cs >= atol(argv[3]))      // a debugging aid: name each case from N on (stderr)
            fprintf(stderr, "case %ld %s a %d b %d c %d\n", cs, fn_names[f], a, b, c);

        cur_log = &log_c; log_c.n = 0; call_no = 0;
        long long vc = run(f, false, a, b, c);
        world_get(&wc);

        world_set(&w0);
        cur_log = &log_r; log_r.n = 0; call_no = 0;
        long long vr = run(f, true, a, b, c);
        world_get(&wr);

        calls[f]++;
        bool same = vc == vr && log_c.n == log_r.n && !memcmp(log_c.v, log_r.v, sizeof(uint64_t) * log_c.n) &&
                    !memcmp(&wc, &wr, sizeof wc);
        if (!same) {
            if (diffs[f] < 3) {
                int k = 0;
                while (k < log_c.n && k < log_r.n && log_c.v[k] == log_r.v[k])
                    k++;
                fprintf(out, "  differs: %s case %ld (a %d b %d c %d): result %lld / %lld, log %d / %d (first at %d: %llx / %llx), world %s\n",
                        fn_names[f], cs, a, b, c, vc, vr, log_c.n, log_r.n, k, k < log_c.n ? (unsigned long long)log_c.v[k] : 0ull,
                        k < log_r.n ? (unsigned long long)log_r.v[k] : 0ull, memcmp(&wc, &wr, sizeof wc) ? "differs" : "same");
                fprintf(out, "    log before the difference:");
                for (int j = k > 12 ? k - 12 : 0; j < k; j++)
                    fprintf(out, " %llx", (unsigned long long)log_c.v[j]);
                fprintf(out, "\n");
            }
            diffs[f]++;
            total++;
        }
    }
    fprintf(out, "skill_spell difftest: %ld cases, seed %llu\n", cases, (unsigned long long)seed);
    for (int f = 0; f < F_COUNT; f++)
        fprintf(out, "  %-32s %8ld calls %8ld differences\n", fn_names[f], calls[f], diffs[f]);
    fprintf(out, "skill_spell difftest total: %ld differences\n", total);
    fflush(out);
    return total ? 1 : 0;
}
