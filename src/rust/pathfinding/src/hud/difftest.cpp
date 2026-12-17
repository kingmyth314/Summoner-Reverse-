// The differential test of the Rust port's hud module (2026-12-17, round 8; src/rust/notes/hud.md): all 61 functions of
// game/new_hud.cpp (screen 0, the in-game HUD) on random states, the C++ reference body (cpp_<name>, the unit compiled
// with RUST_HUD) against the Rust export (rs_hud_<name>), with stand-ins for every game function the unit and the glue's
// shims call. Unlike the ui_screens test, the glue's shims read real structures (Character, Player, obj, lobj,
// lc_entry, the camera), so each case builds a small world: a party ring of 0-6 players over calloc'd Characters (with
// char_info), an obj_active_list ring with items, level objects and containers, the camera, multiplayer records.
// Each stand-in logs its call (an id and its arguments: numbers, float bits, the contents of strings, an id for a
// colour or a callback, the index of a world object) and answers from a hash of the case seed and the call's position
// in the log, so two sides that make the same calls in the same order get the same answers and any other order shows.
// After each side the log, the return value and the state (the unit's .bss, hud_target_mode, the world pick globals,
// the level-exit flags, game_flags, the Characters' bytes and the camera) are kept; the state is written back before
// the other side runs. Built and run by tools/rust-hud-difftest.mjs. Not original code; no game files.
//
//   hud-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <new>
#include "engine/rust/hud_rust.h"
#include "vsdk/gr/gr.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/vfile/file.h"
#include "vsdk/localize/localize.h"
#include "vsdk/ca/character_instance.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/gametarget.h"
#include "summoner/interface/interface.h"
#include "engine/ai/ai.h"
#include "engine/camera/camera.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/objects.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "engine/spells/spells.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/unnamed_netsession_0x440b40.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "summoner/interface/new_hud.h"

// Not in new_hud.h (interface_set_screen calls it by name).
void hud_leave();

// ---- The unit's data (defined by the unit; mirrors with asm labels, no header declares them) ------------------------

struct slot_m { Character *character; int state; int timer; int species; };
extern ui_button_def hud_button_defs[62];
extern ui_button_state hud_buttons[62];
extern int hud_hot_button_used, hud_pause_bm, hud_shown_camera_mode, hud_hover_button;
extern slot_m t_slots[5] asm("hud_portrait_slots");
extern int t_hot_timer asm("hud_hot_button_timer");
extern int hud_flash_paused_bm;
extern int t_death_timer asm("hud_death_timer");
extern int t_forced_timer asm("hud_camera_forced_timer");
extern int hud_drag_icon_x, hud_drag_icon_y, hud_drag_icon_w, hud_drag_icon_h;
extern unsigned int t_drag asm("hud_drag_flags");
extern int hud_hot_button_hover, hud_pause_frames, hud_mouse_mode, hud_flash_paused_frames, hud_portrait_count,
    hud_selected_portrait;
extern float hud_flash_paused_anim_time, hud_pause_anim_time;
extern int t_mode_timer asm("hud_camera_mode_timer");

// ---- The other units' data the unit and the glue read (defined here) -------------------------------------------------

int game_flags;
int game_mouse_x, game_mouse_y;
unsigned int player_input[3];
int resolution_index;
int ui_hires;
const char *ui_bitmap_suffix_tga[2] = { "640.tga", "1024.tga" };
int path_interface = 7, path_savegame = 9;
char *localize_strings[1000];
int cur_level_index;
int hud_target_mode;
Character *world_hover_portrait_character;
bool world_pick_portrait_clicked;
void *world_hover_object;
int world_interact_kind;
void *world_interact_object;
char *level_exit_trigger;
unsigned int level_exit_block_flags;
bool game_frozen;
vector3 level_exit_return_pos;
bool combat_mode;
float reported_frametime;
float interface_pulse_time;
float exp_interact_range = 5.0f;
int mp_trade_state;
int skills_icon_bms[56][4];
int spells_icon_bms[38][4];
extern const int ui_choice_popup_margin[3] = { 10, 12, 16 };
extern const int ui_choice_popup_margin_y[3] = { 8, 10, 13 };
gr::Mode gr_bitmap_wrap_mode(1, 2, 3, 3, 0, 3);
gr::Mode gr_string_mode(3, 2, 3, 3, 0, 3);
gr::Mode gr_rect_mode(0, 0, 0, 3, 0, 3);
Color ui_color_text, ui_color_text_box_bg, ui_color_dark_red, ui_color_dark_blue;
Character *cur_character;
Character *cur_summon;
mp_player *mp_local_player;
mp_netgame_info mp_netgame;
SummonerOptions Summoner_options;
lc_entry lc_entries[50];
int lc_entry_count;
skill_info skill_table[MAX_SKILLS];
char **spell_display_names[MAX_SPELLS];
// Class objects: their constructors are stubs generated by the test tool (they do nothing); fields set per case.
Player party_list;
obj obj_active_list;
camera game_camera;
savegame savegame_state;
s3d_level level_s3d;
conversation conversation_db;

extern "C" {
extern void (*const hud_cb_ptr_level_exit_step_back_thunk)(int);
extern void (*const hud_cb_ptr_confirm_level_exit_cb)(int);
extern void (*const hud_cb_ptr_key_h_cb)(int);
extern void (*const hud_cb_ptr_confirm_quit_cb)(int);
}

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

// ---- The world --------------------------------------------------------------------------------------------------------

#define NCHARS 6
#define NITEMS 3
#define NLOBJS 5
static Character *chars[NCHARS];
static char_info infos[NCHARS];
static Player *players[NCHARS];
static mp_player *mps[2];
static item_obj *items[NITEMS];
static lobj lobj_mem[NLOBJS];
static const int species_pool[] = { 0, 1, 2, 3, 4, 0x90, 9, 0xce, 77, -1 };

// An id for a pointer into the world (logged instead of the address, which is the same on both sides anyway).
static uint64_t wid(const void *p)
{
    if (!p)
        return 0;
    for (int i = 0; i < NCHARS; i++)
        if (p == chars[i])
            return 0x100 + i;
    for (int i = 0; i < NCHARS; i++)
        if (p == players[i])
            return 0x200 + i;
    for (int i = 0; i < NITEMS; i++)
        if (p == items[i])
            return 0x300 + i;
    for (int i = 0; i < NLOBJS; i++)
        if (p == &lobj_mem[i])
            return 0x400 + i;
    for (int i = 0; i < 2; i++)
        if (p == mps[i])
            return 0x500 + i;
    return 0xbad;
}

static float rf(uint64_t r, float lo, float hi) { return lo + (hi - lo) * (float)((r >> 11) % 100000) / 100000.0f; }

static uint64_t rng_s;
static uint64_t rnd() { rng_s = mix(rng_s + 0x9e3779b97f4a7c15ull); return rng_s; }
static int rn(int n) { return (int)(rnd() % (uint64_t)n); }

static void world_alloc()
{
    for (int i = 0; i < NCHARS; i++) {
        chars[i] = (Character *)calloc(1, sizeof(Character));
        players[i] = (Player *)calloc(1, sizeof(Player));
    }
    for (int i = 0; i < NITEMS; i++)
        items[i] = (item_obj *)calloc(1, sizeof(item_obj));
    for (int i = 0; i < 2; i++)
        mps[i] = (mp_player *)calloc(1, sizeof(mp_player));
    static char buf[1000][48];
    for (int i = 0; i < 1000; i++) {
        snprintf(buf[i], sizeof buf[i], "T%d", i);
        localize_strings[i] = buf[i];
    }
    localize_strings[650] = (char *)"Enter %s?";
    localize_strings[653] = (char *)"Exit to %s?";
    localize_strings[659] = (char *)"Cannot save in %s.";
    localize_strings[955] = (char *)"%s\nHP: %d/%d\nAP: %d/%d";
    for (int i = 0; i < MAX_SKILLS; i++)
        skill_table[i].name = &localize_strings[(i * 7) % 900];
    for (int i = 0; i < MAX_SPELLS; i++)
        spell_display_names[i] = i % 9 == 4 ? NULL : &localize_strings[(i * 11) % 900];
    for (int i = 0; i < 56; i++)
        for (int f = 0; f < 4; f++)
            skills_icon_bms[i][f] = 1000 + i * 4 + f;
    for (int i = 0; i < 38; i++)
        for (int f = 0; f < 4; f++)
            spells_icon_bms[i][f] = 2000 + i * 4 + f;
}

static void world_build()
{
    // Characters.
    for (int i = 0; i < NCHARS; i++) {
        Character *c = chars[i];
        memset(c, 0, sizeof(Character));
        static const unsigned flag_bits[] = { 0x100, 0x4000, 0x8a, 0x2, 0x80, 0x8 };
        unsigned f = 0;
        for (int k = 0; k < 6; k++)
            if (rn(5) == 0)
                f |= flag_bits[k];
        c->flags = f;
        c->obj_flags = rn(4);
        static const float hps[] = { -1.0f, 0.0f, 5.0f, 20.0f, 50.0f, 300.0f, 1.5f, 1e9f };
        c->hp = hps[rn(8)];
        c->ap = (short)(rn(400) - 50);
        c->type = rn(3) == 0 ? 3 : (rn(2) ? 7 : 11);
        c->handle = i + 1;
        c->pos.x = rf(rnd(), -6, 6); c->pos.y = rf(rnd(), -4, 4); c->pos.z = rf(rnd(), -6, 6);
        infos[i].species = species_pool[rn(10)];
        c->info = &infos[i];
        c->instance = (character_instance *)(uintptr_t)(0x7000 + i);
    }
    // Multiplayer records.
    for (int i = 0; i < 2; i++) {
        memset(mps[i], 0, sizeof(mp_player));
        mps[i]->flags = rn(2) | (rn(4) == 0 ? 0x80000000u : 0);
        mps[i]->type = rn(10);
        mps[i]->id = i + 3;
        snprintf(mps[i]->name, sizeof mps[i]->name, "Player%d", i);
    }
    mp_local_player = rn(3) ? mps[0] : NULL;
    mp_netgame.state = rn(3) ? 5 : rn(6);
    mp_trade_state = rn(3);
    // The party ring.
    int np = rn(NCHARS + 1);
    Player *prev = &party_list;
    for (int i = 0; i < np; i++) {
        Player *p = players[i];
        memset(p, 0, sizeof(Player));
        p->handle = rn(8) == 0 ? 99 : rn(NCHARS) + 1;   // 99: no character
        p->flags = rn(8);
        p->skill_points = rn(3) - 1;
        p->mp_owner = mps[rn(2)];
        prev->next = p;
        p->prev = prev;
        prev = p;
    }
    prev->next = &party_list;
    party_list.prev = prev;
    cur_character = chars[rn(NCHARS)];
    cur_summon = rn(2) ? chars[rn(NCHARS)] : NULL;
    // The object ring: some characters and items.
    obj *o = &obj_active_list;
    for (int i = 0; i < NCHARS; i++)
        if (rn(2)) {
            o->next = chars[i];
            o = chars[i];
        }
    for (int i = 0; i < NITEMS; i++) {
        item_obj *it = items[i];
        memset((void *)it, 0, sizeof(item_obj));
        it->type = rn(3) == 0 ? 11 : 3;
        it->obj_flags = rn(4);
        it->pos.x = rf(rnd(), -5, 5); it->pos.y = rf(rnd(), -4, 4); it->pos.z = rf(rnd(), -5, 5);
        if (rn(3)) {
            o->next = it;
            o = it;
        }
    }
    o->next = &obj_active_list;
    // Level objects and containers.
    level_s3d.num_meshes = rn(NLOBJS + 1);
    level_s3d.meshes = lobj_mem;
    for (int i = 0; i < NLOBJS; i++) {
        lobj *l = &lobj_mem[i];
        memset(l, 0, sizeof(lobj));
        l->flags = (rn(2) ? 0x100 : 0) | (rn(3) == 0 ? 0x80 : 0);
        l->centre.x = rf(rnd(), -8, 8); l->centre.y = rf(rnd(), -4, 4); l->centre.z = rf(rnd(), -8, 8);
        l->pos.x = rf(rnd(), -8, 8); l->pos.y = rf(rnd(), -4, 4); l->pos.z = rf(rnd(), -8, 8);
        l->bbox_min.x = rf(rnd(), -9, 0); l->bbox_max.x = rf(rnd(), 0, 9);
    }
    lc_entry_count = rn(5);
    for (int i = 0; i < 5; i++) {
        lc_entries[i].object = &lobj_mem[rn(NLOBJS)];
        lc_entries[i].flags = rn(2);
        lc_entries[i].gold = rn(3) - 1;
    }
    exp_interact_range = rn(3) ? 5.0f : rf(rnd(), 1, 9);
    // The camera.
    game_camera.mode = rn(7);
    game_camera.prev_mode = rn(5);
    game_camera.high_view_suppressed = rn(2);
    // Globals.
    static const int flag_pool[] = { 1, 1, 1, 2, 4, 0x20, 0x100, 0x1000, 0x40000 };
    game_flags = flag_pool[rn(9)] | (rn(3) == 0 ? flag_pool[rn(9)] : 0);
    if (rn(3))
        game_flags |= 1;
    game_mouse_x = rn(1100) - 20;
    game_mouse_y = rn(800) - 20;
    player_input[0] = rn(4) == 0 ? 0x10 : 0;
    resolution_index = rn(3);
    ui_hires = rn(2);
    cur_level_index = rn(4) == 0 ? 4 : rn(50);
    hud_target_mode = rn(4) - 2;
    world_hover_portrait_character = NULL;
    world_pick_portrait_clicked = rn(2);
    world_hover_object = NULL;
    world_interact_kind = rn(5);
    world_interact_object = NULL;
    static char trig[] = "trigger";
    level_exit_trigger = rn(3) ? trig : NULL;
    level_exit_block_flags = rn(2) ? 0 : rn(4);
    game_frozen = rn(4) == 0;
    level_exit_return_pos.x = 1.5f; level_exit_return_pos.y = 2.5f; level_exit_return_pos.z = -3.0f;
    combat_mode = rn(2);
    reported_frametime = rf(rnd(), 0, 0.2f);
    interface_pulse_time = rf(rnd(), 0, 40);
    Summoner_options.solo_confirm = rn(2);
    ui_color_text.r = 10; ui_color_text.g = 20; ui_color_text.b = 30; ui_color_text.a = 40;
    // The unit's state.
    for (int i = 0; i < 62; i++) {
        ui_button_state *b = &hud_buttons[i];
        b->flags = rn(8);
        b->bitmap = rn(5) == 0 ? -1 : rn(2800);
        b->x = rn(1024); b->y = rn(768); b->w = rn(80); b->h = rn(80);
        if (rn(10) == 0)
            hud_button_defs[i].flags ^= 1 << rn(6);   // the definition table's flags too (restored per case)
    }
    hud_portrait_count = rn(6);
    for (int i = 0; i < 5; i++) {
        t_slots[i].character = (i < hud_portrait_count || rn(2)) ? chars[rn(NCHARS)] : NULL;
        t_slots[i].state = rn(7);
        t_slots[i].timer = rn(3) == 0 ? -1 : rn(5000);
        t_slots[i].species = rn(7) - 1;
    }
    hud_selected_portrait = rn(6) - 1;
    hud_hover_button = rn(66) - 2;
    hud_hot_button_hover = rn(8) - 1;
    hud_hot_button_used = rn(8) - 1;
    hud_mouse_mode = rn(8);
    hud_shown_camera_mode = rn(6) - 1;
    hud_pause_bm = rn(4) == 0 ? -1 : rn(2000);
    hud_flash_paused_bm = rn(4) == 0 ? -1 : rn(2000);
    hud_pause_frames = rn(20);
    hud_flash_paused_frames = rn(20);
    hud_pause_anim_time = rf(rnd(), 0, 20);
    hud_flash_paused_anim_time = rf(rnd(), 0, 20);
    t_hot_timer = rn(3) == 0 ? -1 : rn(5000);
    t_death_timer = rn(3) == 0 ? -1 : rn(5000);
    t_forced_timer = rn(3) == 0 ? -1 : rn(5000);
    t_mode_timer = rn(3) == 0 ? -1 : rn(5000);
    hud_drag_icon_x = rn(1024); hud_drag_icon_y = rn(768); hud_drag_icon_w = rn(64); hud_drag_icon_h = rn(64);
    t_drag = (unsigned)rn(32) | ((unsigned)rn(38) << 5);
    if (hud_mouse_mode == 6)
        mp_local_player = mps[0];   // mode 6 (multiplayer only) reads the local player's id without a test
}

// ---- The state kept after each side -------------------------------------------------------------------------------------

struct state_t {
    ui_button_def defs[62];
    ui_button_state buttons[62];
    slot_m slots[5];
    int ints[32];
    float floats[2];
    void *ptrs[4];
    unsigned char chars_bytes[NCHARS][sizeof(Character)];
    unsigned char camera_bytes[sizeof(camera)];
    vector3 ret_pos;
};
static void save_state(state_t *s)
{
    memcpy(s->defs, hud_button_defs, sizeof s->defs);
    memcpy(s->buttons, hud_buttons, sizeof s->buttons);
    memcpy(s->slots, t_slots, sizeof s->slots);
    int k = 0;
    int *iv[] = { &hud_hot_button_used, &hud_pause_bm, &hud_shown_camera_mode, &hud_hover_button, &t_hot_timer,
                  &hud_flash_paused_bm, &t_death_timer, &t_forced_timer, &hud_drag_icon_x, &hud_drag_icon_y,
                  &hud_drag_icon_w, &hud_drag_icon_h, (int *)&t_drag, &hud_hot_button_hover, &hud_pause_frames,
                  &hud_mouse_mode, &hud_flash_paused_frames, &hud_portrait_count, &hud_selected_portrait, &t_mode_timer,
                  &hud_target_mode, &world_interact_kind, &game_flags };
    for (int *p : iv)
        s->ints[k++] = *p;
    s->ints[k++] = world_pick_portrait_clicked;
    s->ints[k++] = game_frozen;
    while (k < 32)
        s->ints[k++] = 0;
    s->floats[0] = hud_flash_paused_anim_time;
    s->floats[1] = hud_pause_anim_time;
    s->ptrs[0] = world_hover_portrait_character;
    s->ptrs[1] = world_hover_object;
    s->ptrs[2] = world_interact_object;
    s->ptrs[3] = level_exit_trigger;
    for (int i = 0; i < NCHARS; i++)
        memcpy(s->chars_bytes[i], chars[i], sizeof(Character));
    memcpy(s->camera_bytes, &game_camera, sizeof(camera));
    s->ret_pos = level_exit_return_pos;
}
static void load_state(const state_t *s)
{
    memcpy(hud_button_defs, s->defs, sizeof s->defs);
    memcpy(hud_buttons, s->buttons, sizeof s->buttons);
    memcpy(t_slots, s->slots, sizeof s->slots);
    int k = 0;
    int *iv[] = { &hud_hot_button_used, &hud_pause_bm, &hud_shown_camera_mode, &hud_hover_button, &t_hot_timer,
                  &hud_flash_paused_bm, &t_death_timer, &t_forced_timer, &hud_drag_icon_x, &hud_drag_icon_y,
                  &hud_drag_icon_w, &hud_drag_icon_h, (int *)&t_drag, &hud_hot_button_hover, &hud_pause_frames,
                  &hud_mouse_mode, &hud_flash_paused_frames, &hud_portrait_count, &hud_selected_portrait, &t_mode_timer,
                  &hud_target_mode, &world_interact_kind, &game_flags };
    for (int *p : iv)
        *p = s->ints[k++];
    world_pick_portrait_clicked = s->ints[k++];
    game_frozen = s->ints[k++];
    hud_flash_paused_anim_time = s->floats[0];
    hud_pause_anim_time = s->floats[1];
    world_hover_portrait_character = (Character *)s->ptrs[0];
    world_hover_object = s->ptrs[1];
    world_interact_object = s->ptrs[2];
    level_exit_trigger = (char *)s->ptrs[3];
    for (int i = 0; i < NCHARS; i++)
        memcpy(chars[i], s->chars_bytes[i], sizeof(Character));
    memcpy(&game_camera, s->camera_bytes, sizeof(camera));
}

// ---- The stand-ins ---------------------------------------------------------------------------------------------------

static const float scales[] = { 1.0f, 2.5f, 1.3333334f, 0.625f, 1.40625f, 0.7f, 1.6f, 2.0833333f, 0.0f, 3.1f };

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
    *w = ans_int(5, 300) - 1;
    *h = ans_int(6, 300) - 1;
}
int bm_get_num_frames(int bm, float *secs)
{
    call(5); lg(bm); lg(secs != NULL);
    return ans_int(7, 20);
}
GameTimer::GameTimer() { value = -1; }
void GameTimer::SetTimeout(int ms) { call(6); lg(wid(this)); lg(ms); value = 1000 + ms + ans_int(8, 50); }
void GameTimer::invalidate() { call(7); value = -1; }
bool GameTimer::valid() { call(8); return value != -1; }
bool GameTimer::elapsed() { call(9); return value != -1 && ans_bool(9, 50); }
int GameTimer::GetRemainingTime() { call(10); return ans_int(10, 3600) - 300; }
void statscreen_refresh_anim(Character *c) { call(11); lg(wid(c)); }
bool tutorial_frame(int key) { call(12); lg(key); return ans_bool(11, 10); }
void tutorial_draw() { call(13); }
int interface_get_screen() { static const int s[] = { 0, 0, 0, 3, 4, 5, 6, 9, 13, 2 }; call(14); return s[ans_int(12, 10)]; }
void interface_set_screen(int id, void *arg) { call(15); lg(id); lg(arg ? *(unsigned char *)arg : 0x100); }
bool interface_input_ready() { call(16); return ans_bool(13, 60); }
Character *living_from_handle(int handle)
{
    call(17); lg(handle);
    if (handle >= 1 && handle <= NCHARS && !ans_bool(14, 10))
        return chars[handle - 1];
    return NULL;
}
Player *player_from_handle(int handle)
{
    call(18); lg(handle);
    return ans_bool(15, 20) ? NULL : players[ans_int(16, NCHARS)];
}
int Character::get_max_stat(int stat) { call(19); lg(wid(this)); lg(stat); return ans_int(17, 10) == 0 ? 0 : ans_int(18, 300); }
move_info *Character::get_current_move() { call(20); lg(wid(this)); return ans_bool(19, 50) ? NULL : (move_info *)(uintptr_t)8; }
void Character::get_display_name(char *buf) { call(21); lg(wid(this)); snprintf(buf, 64, "Name%d", ans_int(20, 9)); }
void Character::set_6ac(float v) { call(22); lg(wid(this)); lg(fb(v)); }
void Character::set_locomotion_speed(float v) { call(23); lg(wid(this)); lg(fb(v)); }
void Character::update_locomotion_anim() { call(24); lg(wid(this)); }
void character_instance::clear_action_anims() { call(25); lg((uintptr_t)this); }
void character_instance::clear_state_anims() { call(26); lg((uintptr_t)this); }
void ai_state::goals_clear() { call(27); }
void ai_state::go_idle() { call(28); }
bool ai_state::is_mode(int m, int sub) { call(29); lg(m); lg(sub); return ans_bool(21, 20); }
int ai_state::get_mode() { call(30); return ans_int(22, 6); }
bool ai_state::is_combat_e_or_sneak_attack() { call(31); return ans_bool(23, 30); }
bool item_obj::is_in_view() { call(32); lg(wid(this)); return ans_bool(24, 40); }
bool character_is_locally_controlled(Character *c) { call(33); lg(wid(c)); return ans_bool(25, 50); }
bool savegame::hot_button_get(int *kind, int *id, int member, int slot)
{
    call(34); lg(member); lg(slot);
    if (!ans_bool(26, 60))
        return false;
    *kind = ans_int(27, 2);
    *id = *kind ? ans_int(28, 56) : ans_int(29, 38);
    if (*kind && ans_bool(30, 15))
        *id = 0x14 + ans_int(31, 2);   // Appraise, Pick Lock
    if (*kind && ans_bool(32, 10))
        *id = 0x34;                    // Banish Summon
    return true;
}
void savegame::hot_button_set(int kind, int id, int member, int slot) { call(35); lg(kind); lg(id); lg(member); lg(slot); }
void savegame::hot_button_clear(int member, int slot) { call(36); lg(member); lg(slot); }
bool skill_is_usable(int id, Character *c) { call(37); lg(id); lg(wid(c)); return ans_bool(33, 70); }
bool skill_is_available(int id, Character *c) { call(38); lg(id); lg(wid(c)); return ans_bool(34, 70); }
bool character_can_cast_now(Character *c) { call(39); lg(wid(c)); return ans_bool(35, 70); }
bool spell_is_usable(int id, Character *c, bool b) { call(40); lg(id); lg(wid(c)); lg(b); return ans_bool(36, 70); }
bool character_use_skill(int id, void *target, Character *c) { call(41); lg(id); lg(wid(target)); lg(wid(c)); return ans_bool(37, 50); }
void character_cast_spell(int id, Character *c) { call(42); lg(id); lg(wid(c)); }
int game_play_sound(int handle, float volume, float pan, int unused, int group)
{
    call(43); lg(handle); lg(fb(volume)); lg(fb(pan)); lg(unused); lg(group);
    return ans_int(38, 100);
}
bool point_in_rect(int px, int py, int x, int y, int w, int h)
{
    call(44); lg(px); lg(py); lg(x); lg(y); lg(w); lg(h);
    return px >= x && px < x + w && py >= y && py < y + h;
}
bool mouse_was_pressed(int button) { call(45); lg(button); return ans_bool(39, 30); }
bool mouse_is_down(int button) { call(46); lg(button); return ans_bool(40, 50); }
void ui_tooltip_set(int x, int y, int w, int h, const char *text) { call(47); lg(x); lg(y); lg(w); lg(h); lg(sh(text)); }
bool ui_message_box_is_active() { call(48); return ans_bool(41, 20); }
static uint64_t cb_id(void (*cb)(int))
{
    if (!cb)
        return 0;
    if (cb == hud_level_exit_step_back_thunk || cb == hud_cb_ptr_level_exit_step_back_thunk)
        return 1;
    if (cb == hud_confirm_level_exit_cb || cb == hud_cb_ptr_confirm_level_exit_cb)
        return 2;
    if (cb == hud_key_h_cb || cb == hud_cb_ptr_key_h_cb)
        return 3;
    if (cb == hud_confirm_quit_cb || cb == hud_cb_ptr_confirm_quit_cb)
        return 4;
    return 0xbad;
}
void ui_message_box_show(const char *title, const char *text, int x, int y, int num_buttons, char **buttons,
                         void (*callback)(int), int flags)
{
    call(49); lg(sh(title)); lg(sh(text)); lg(x); lg(y); lg(num_buttons);
    for (int i = 0; i < num_buttons && i < 4; i++)
        lg(sh(buttons[i]));
    lg(cb_id(callback));
    lg(flags);
}
bool ui_choice_popup_is_active() { call(50); return ans_bool(42, 50); }
int ui_choice_popup_frame(int key) { call(51); lg(key); return ans_int(43, 4) - 2; }
void ui_choice_popup_show(const char *title, int x, int y, int num, char **items, int a, int b, int c)
{
    call(52); lg(sh(title)); lg(x); lg(y); lg(num);
    for (int i = 0; i < num && i < 4; i++)
        lg(sh(items[i]));
    lg(a); lg(b); lg(c);
}
void ui_choice_popup_draw() { call(53); }
int party_cycle(int dir) { call(54); lg(dir); return ans_int(70, 2); }
int party_toggle_hold() { call(55); return ans_int(44, 2); }
void party_select_member(Player *p) { call(56); lg(wid(p)); }
void combat_mode_set(bool on) { call(57); lg(on); }
bool game_is_paused() { call(58); return ans_bool(45, 40); }
void game_pause(int a, int b) { call(59); lg(a); lg(b); }
void game_unpause() { call(60); }
void ai_service_request(ai_service_req *req) { call(61); lg(req->type); }
int level_script_find(const char *name)
{
    static const int edge[] = { -2, -1, 0, 49, 50, 51, 52 };   // the 51-level table's edges often
    call(62); lg(sh(name));
    return ans_bool(46, 50) ? edge[ans_int(71, 7)] : ans_int(72, 62) - 2;
}
void level_format_display_name(char *out, int level)
{
    static const char *const names[] = { "unknown", "UNKNOWN", "Wolong", "Lenele", "", "Iona" };
    call(63); lg(level);
    strcpy(out, names[ans_int(47, 6)]);
}
int level_table_find_id(int level) { call(64); lg(level); return ans_int(48, 7) - 1; }
char *level_table_display_name(int level) { static char n[] = "Arena"; call(65); lg(level); return n; }
int savegame_location_allowed() { call(66); return ans_int(49, 6); }
void open_saveload_screen() { call(67); }
int savegame::read_info(const char *filename, char *level_name, char *script_name, int *unk_a8, float *level_time,
                        char *description, int *version)
{
    call(68); lg(sh(filename)); lg(version != NULL);
    strcpy(level_name, "lvl");
    strcpy(script_name, "scr");
    return ans_int(50, 2);
}
void savegame::set_pending_load(const char *filename, int slot) { call(69); lg(sh(filename)); lg(slot); }
void game_change_level(const char *filename, void *arg) { call(70); lg(sh(filename)); lg(sh((const char *)arg)); }
void file_find_files(file_find_list *list, int path_id, const char *pattern, int flags, void *callback)
{
    call(71); lg(path_id); lg(sh(pattern)); lg(flags); lg(callback != NULL);
    int n = ans_bool(51, 50) ? ans_int(52, 40) : 32 + ans_int(53, 3) - 1;
    file_find_node *head = (file_find_node *)list;
    list->next = head;
    list->prev = head;
    for (int i = 0; i < n; i++) {
        file_find_node *e = new file_find_node;
        e->next = head;
        e->prev = list->prev;
        list->prev->next = e;
        list->prev = e;
    }
}
void saveload_capture_thumbnail() { call(72); }
void conversation::save_state() { call(73); }
int savegame::write(const char *filename, int unk, const char *description) { call(74); lg(sh(filename)); lg(unk); lg(sh(description)); return ans_int(54, 2); }
void hud_show_message(const char *text) { call(75); lg(sh(text)); }
bool camera::cycle_mode() { call(76); return ans_bool(55, 50); }
void lobj_get_bbox(int index, vector3 *mins, vector3 *maxs)
{
    call(77); lg(index);
    *mins = lobj_mem[index].bbox_min;
    *maxs = lobj_mem[index].bbox_max;
}
bool gr_cull_bounding_box(vector3 *mins, vector3 *maxs) { call(78); lg(fb(mins->x)); lg(fb(maxs->x)); return ans_bool(56, 30); }
bool door_in_use_range(Character *c, lobj *door) { call(79); lg(wid(c)); lg(wid(door)); return ans_bool(57, 60); }
void gameseq_set_state(int state) { call(80); lg(state); }
void ClearFrameFlag5bd77c() { call(81); }
void ClearFrameFlag5bd504() { call(82); }
void ui_gr_get_clip(int *x, int *y, int *w, int *h) { call(83); *x = 1; *y = 2; *w = 3 + ans_int(58, 900); *h = 4; }
namespace gr { void ui_set_clip(int x, int y, int w, int h) { call(84); lg(x); lg(y); lg(w); lg(h); } }
int ui_gr_screen_width() { call(85); return 600 + ans_int(59, 700); }
int ui_gr_screen_height() { call(86); return 400 + ans_int(60, 500); }
void gr_set_color(int r, int g, int b, int a) { call(87); lg(r); lg(g); lg(b); lg(a); }
void gr_set_color_ptr(Color *c)
{
    call(88);
    if (c == &ui_color_text) lg(1);
    else if (c == &ui_color_text_box_bg) lg(2);
    else if (c == &ui_color_dark_red) lg(3);
    else if (c == &ui_color_dark_blue) lg(4);
    else lg(0x10000 | ((uint64_t)c->r << 24) | (c->g << 16) | (c->b << 8) | c->a);
}
Color::Color(int r, int g, int b, int a) { call(89); lg(r); lg(g); lg(b); lg(a); this->r = r; this->g = g; this->b = b; this->a = a; }
void ui_bitmap_scaled(int bm, int x, int y, gr::Mode mode) { call(90); lg(bm); lg(x); lg(y); lg(mb(mode)); }
void ui_gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int shh, gr::Mode mode)
{
    call(91); lg(bm); lg(x); lg(y); lg(w); lg(h); lg(sx); lg(sy); lg(sw); lg(shh); lg(mb(mode));
}
void ui_gr_rect(int x, int y, int w, int h, gr::Mode mode, float z) { call(92); lg(x); lg(y); lg(w); lg(h); lg(mb(mode)); lg(fb(z)); }
void ui_gr_string(int x, int y, const char *s, int font, gr::Mode mode) { call(93); lg(x); lg(y); lg(sh(s)); lg(font); lg(mb(mode)); }
void gr_get_string_size(int *w, int *h, const char *s, int len, int font)
{
    call(94); lg(sh(s)); lg(len); lg(font);
    *w = ans_int(61, 300);
    *h = ans_int(62, 40);
}
int gr_get_font_height(int font) { call(95); lg(font); return ans_int(63, 40); }
char *gr_string_truncate_ellipsis(char *dest, const char *s, int max_w, int font)
{
    call(96); lg(sh(s)); lg(max_w); lg(font);
    strcpy(dest, s);
    return dest;
}
void ui_draw_panel_frame(int x, int y, int w, int h) { call(97); lg(x); lg(y); lg(w); lg(h); }
static float pulse_val(int id)
{
    static const float v[] = { 1.0f, 0.0f, 0.5f, 0.25f, 0.999f, 0.6f, 0.3333333f, 0.123456f };
    return v[ans_int(id, 8)];
}
void color_pulse_scale(float *r, float *g, float *b, float bias)
{
    call(98); lg(fb(*r)); lg(fb(*g)); lg(fb(*b)); lg(fb(bias));
    *r = pulse_val(64); *g = pulse_val(65); *b = pulse_val(66);
}
void ui_apply_pulse_rgb(float *r, float *g, float *b, float offset)
{
    call(99); lg(fb(*r)); lg(fb(*g)); lg(fb(*b)); lg(fb(offset));
    *r = pulse_val(67); *g = pulse_val(68); *b = pulse_val(69);
}
char *localize_string_or_invalid(char **p)
{
    call(100); lg(p ? sh(*p) : 0x77);
    return (p && *p) ? *p : (char *)"INVALID";
}
void mp_remove_player(mp_player *p, int reason) { call(101); lg(wid(p)); lg(reason); }
void mp_respawn_and_notify(int id) { call(102); lg(id); }
void mp_player_disconnected(int reason, bool quit) { call(103); lg(reason); lg(quit); }

// ---- The public names: the C++ bodies (the glue's own are renamed by the tool) -----------------------------------------

void hud_load_bitmaps() { cpp_hud_load_bitmaps(); }
void hud_init() { cpp_hud_init(); }
void hud_leave() { cpp_hud_leave(); }
int hud_frame(int key) { return cpp_hud_frame(key); }
void hud_update_portraits() { cpp_hud_update_portraits(); }
void hud_portrait_set_state(int slot, int state) { cpp_hud_portrait_set_state(slot, state); }
void hud_update_anim_time() { cpp_hud_update_anim_time(); }
void hud_update_combat_buttons() { cpp_hud_update_combat_buttons(); }
void hud_confirm_level_exit() { cpp_hud_confirm_level_exit(); }
void hud_level_exit_step_back_thunk(int button) { cpp_hud_level_exit_step_back_thunk(button); }
void hud_level_exit_step_back() { cpp_hud_level_exit_step_back(); }
void hud_confirm_level_exit_cb(int button) { cpp_hud_confirm_level_exit_cb(button); }
int hud_handle_keys(int key) { return cpp_hud_handle_keys(key); }
void hud_key_save() { cpp_hud_key_save(); }
void hud_select_party_member(int n) { cpp_hud_select_party_member(n); }
void hud_key_playmenu() { cpp_hud_key_playmenu(); }
void hud_key_help() { cpp_hud_key_help(); }
void hud_key_pause() { cpp_hud_key_pause(); }
void hud_toggle_solo_mode() { cpp_hud_toggle_solo_mode(); }
void hud_key_h_cb(int button) { cpp_hud_key_h_cb(button); }
void hud_key_automap() { cpp_hud_key_automap(); }
void hud_toggle_combat_mode() { cpp_hud_toggle_combat_mode(); }
void hud_key_status() { cpp_hud_key_status(); }
void hud_key_spells() { cpp_hud_key_spells(); }
void hud_key_journal() { cpp_hud_key_journal(); }
void hud_key_inventory() { cpp_hud_key_inventory(); }
void hud_key_skills() { cpp_hud_key_skills(); }
void hud_interact_nearest() { cpp_hud_interact_nearest(); }
void quickload() { cpp_quickload(); }
void quicksave() { cpp_quicksave(); }
void hud_key_camera() { cpp_hud_key_camera(); }
void hud_use_hot_button(int slot) { cpp_hud_use_hot_button(slot); }
void hud_draw_tooltips(int n, bool hot_button) { cpp_hud_draw_tooltips(n, hot_button); }
void hud_update_buttons() { cpp_hud_update_buttons(); }
void hud_button_action(int button) { cpp_hud_button_action(button); }
void hud_portraits_handle_click() { cpp_hud_portraits_handle_click(); }
void hud_portrait_action(int button) { cpp_hud_portrait_action(button); }
void hud_hot_buttons_handle_click() { cpp_hud_hot_buttons_handle_click(); }
void hud_hot_buttons_drag() { cpp_hud_hot_buttons_drag(); }
int hud_death_timer_frame(int key) { return cpp_hud_death_timer_frame(key); }
int hud_confirm_quit(int key) { return cpp_hud_confirm_quit(key); }
void hud_confirm_quit_cb(int button) { cpp_hud_confirm_quit_cb(button); }
void death_popup() { cpp_death_popup(); }
void hud_draw() { cpp_hud_draw(); }
Color hud_portrait_get_color(int n) { return cpp_hud_portrait_get_color(n); }
void hud_draw_camera_mode() { cpp_hud_draw_camera_mode(); }
void hud_draw_camera_forced_icon() { cpp_hud_draw_camera_forced_icon(); }
void hud_draw_health_bars() { cpp_hud_draw_health_bars(); }
void hud_draw_animated_icons() { cpp_hud_draw_animated_icons(); }
void hud_draw_hot_buttons() { cpp_hud_draw_hot_buttons(); }
void draw_game_over() { cpp_draw_game_over(); }
void mp_draw_loading_status() { cpp_mp_draw_loading_status(); }
int hud_get_panel_height() { return cpp_hud_get_panel_height(); }
bool hud_mouse_in_panel(int x, int y) { return cpp_hud_mouse_in_panel(x, y); }
void hud_drag_icon_begin(int x, int y, int w, int h, int kind, int id) { cpp_hud_drag_icon_begin(x, y, w, h, kind, id); }
void hud_drag_icon_end() { cpp_hud_drag_icon_end(); }
void hud_drag_icon_draw() { cpp_hud_drag_icon_draw(); }
void hud_mode_set_5() { cpp_hud_mode_set_5(); }
void hud_party_dead() { cpp_hud_party_dead(); }
void hud_dead_clear_popups() { cpp_hud_dead_clear_popups(); }
void hud_mode_reset() { cpp_hud_mode_reset(); }

// ---- The driver -------------------------------------------------------------------------------------------------------

static const char *const names[RS_HUD_COUNT] = {
    "hud_load_bitmaps", "hud_init", "hud_leave", "hud_frame", "hud_update_portraits", "hud_portrait_set_state",
    "hud_update_anim_time", "hud_update_combat_buttons", "hud_confirm_level_exit", "hud_level_exit_step_back_thunk",
    "hud_level_exit_step_back", "hud_confirm_level_exit_cb", "hud_handle_keys", "hud_key_save",
    "hud_select_party_member", "hud_key_playmenu", "hud_key_help", "hud_key_pause", "hud_toggle_solo_mode",
    "hud_key_h_cb", "hud_key_automap", "hud_toggle_combat_mode", "hud_key_status", "hud_key_spells", "hud_key_journal",
    "hud_key_inventory", "hud_key_skills", "hud_interact_nearest", "quickload", "quicksave", "hud_key_camera",
    "hud_use_hot_button", "hud_draw_tooltips", "hud_update_buttons", "hud_button_action", "hud_portraits_handle_click",
    "hud_portrait_action", "hud_hot_buttons_handle_click", "hud_hot_buttons_drag", "hud_death_timer_frame",
    "hud_confirm_quit", "hud_confirm_quit_cb", "death_popup", "hud_draw", "hud_portrait_get_color",
    "hud_draw_camera_mode", "hud_draw_camera_forced_icon", "hud_draw_health_bars", "hud_draw_animated_icons",
    "hud_draw_hot_buttons", "draw_game_over", "mp_draw_loading_status", "hud_get_panel_height", "hud_mouse_in_panel",
    "hud_drag_icon_begin", "hud_drag_icon_end", "hud_drag_icon_draw", "hud_mode_set_5", "hud_party_dead",
    "hud_dead_clear_popups", "hud_mode_reset",
};

static const int key_pool[] = {
    0, KEY_1, KEY_1 + 1, KEY_1 + 2, KEY_1 + 3, KEY_1 + 4, KEY_6, KEY_C, KEY_H, KEY_I, KEY_M, KEY_Q, KEY_R, KEY_S, KEY_X,
    KEY_TAB, KEY_ENTER, KEY_ESC, KEY_F1, KEY_SPACE, KEY_NUMLOCK, KEY_F2, KEY_F3, KEY_F4, KEY_F5, KEY_F6, KEY_F7, KEY_F8,
    KEY_F9, KEY_F12, KEY_L | KEY_CTRLED, KEY_S | KEY_CTRLED, KEY_TAB | KEY_SHIFTED, KEY_F, KEY_L, KEY_B, 0x44, 0x9d, 0x1234,
};

// One call of function f with arguments from a (the same on both sides). Returns the result as 64 bits.
static uint64_t run(int f, bool rust, const int *a)
{
    int key = key_pool[(unsigned)a[0] % (sizeof key_pool / sizeof key_pool[0])];
#define R(rs, cp) return rust ? (uint64_t)(rs) : (uint64_t)(cp)
#define V(rs, cp) do { if (rust) rs; else cp; return 0; } while (0)
    switch (f) {
    case RS_HUD_LOAD_BITMAPS: V(rs_hud_load_bitmaps(), cpp_hud_load_bitmaps());
    case RS_HUD_INIT: V(rs_hud_init(), cpp_hud_init());
    case RS_HUD_LEAVE: V(rs_hud_leave(), cpp_hud_leave());
    case RS_HUD_FRAME: R(rs_hud_frame(key), cpp_hud_frame(key));
    case RS_HUD_UPDATE_PORTRAITS: V(rs_hud_update_portraits(), cpp_hud_update_portraits());
    case RS_HUD_PORTRAIT_SET_STATE: V(rs_hud_portrait_set_state(a[1] % 7 - 1, a[2] % 8 - 1), cpp_hud_portrait_set_state(a[1] % 7 - 1, a[2] % 8 - 1));
    case RS_HUD_UPDATE_ANIM_TIME: V(rs_hud_update_anim_time(), cpp_hud_update_anim_time());
    case RS_HUD_UPDATE_COMBAT_BUTTONS: V(rs_hud_update_combat_buttons(), cpp_hud_update_combat_buttons());
    case RS_HUD_CONFIRM_LEVEL_EXIT: V(rs_hud_confirm_level_exit(), cpp_hud_confirm_level_exit());
    case RS_HUD_LEVEL_EXIT_STEP_BACK_THUNK: V(rs_hud_level_exit_step_back_thunk(a[1] % 3), cpp_hud_level_exit_step_back_thunk(a[1] % 3));
    case RS_HUD_LEVEL_EXIT_STEP_BACK: V(rs_hud_level_exit_step_back(), cpp_hud_level_exit_step_back());
    case RS_HUD_CONFIRM_LEVEL_EXIT_CB: V(rs_hud_confirm_level_exit_cb(a[1] % 3), cpp_hud_confirm_level_exit_cb(a[1] % 3));
    case RS_HUD_HANDLE_KEYS: R(rs_hud_handle_keys(key), cpp_hud_handle_keys(key));
    case RS_HUD_KEY_SAVE: V(rs_hud_key_save(), cpp_hud_key_save());
    case RS_HUD_SELECT_PARTY_MEMBER: V(rs_hud_select_party_member(a[1] % 8 - 1), cpp_hud_select_party_member(a[1] % 8 - 1));
    case RS_HUD_KEY_PLAYMENU: V(rs_hud_key_playmenu(), cpp_hud_key_playmenu());
    case RS_HUD_KEY_HELP: V(rs_hud_key_help(), cpp_hud_key_help());
    case RS_HUD_KEY_PAUSE: V(rs_hud_key_pause(), cpp_hud_key_pause());
    case RS_HUD_TOGGLE_SOLO_MODE: V(rs_hud_toggle_solo_mode(), cpp_hud_toggle_solo_mode());
    case RS_HUD_KEY_H_CB: V(rs_hud_key_h_cb(a[1] % 3), cpp_hud_key_h_cb(a[1] % 3));
    case RS_HUD_KEY_AUTOMAP: V(rs_hud_key_automap(), cpp_hud_key_automap());
    case RS_HUD_TOGGLE_COMBAT_MODE: V(rs_hud_toggle_combat_mode(), cpp_hud_toggle_combat_mode());
    case RS_HUD_KEY_STATUS: V(rs_hud_key_status(), cpp_hud_key_status());
    case RS_HUD_KEY_SPELLS: V(rs_hud_key_spells(), cpp_hud_key_spells());
    case RS_HUD_KEY_JOURNAL: V(rs_hud_key_journal(), cpp_hud_key_journal());
    case RS_HUD_KEY_INVENTORY: V(rs_hud_key_inventory(), cpp_hud_key_inventory());
    case RS_HUD_KEY_SKILLS: V(rs_hud_key_skills(), cpp_hud_key_skills());
    case RS_HUD_INTERACT_NEAREST: V(rs_hud_interact_nearest(), cpp_hud_interact_nearest());
    case RS_HUD_QUICKLOAD: V(rs_hud_quickload(), cpp_quickload());
    case RS_HUD_QUICKSAVE: V(rs_hud_quicksave(), cpp_quicksave());
    case RS_HUD_KEY_CAMERA: V(rs_hud_key_camera(), cpp_hud_key_camera());
    case RS_HUD_USE_HOT_BUTTON: V(rs_hud_use_hot_button(a[1] % 9 - 1), cpp_hud_use_hot_button(a[1] % 9 - 1));
    case RS_HUD_DRAW_TOOLTIPS: V(rs_hud_draw_tooltips(a[1] % 66 - 2, a[2] & 1), cpp_hud_draw_tooltips(a[1] % 66 - 2, a[2] & 1));
    case RS_HUD_UPDATE_BUTTONS: V(rs_hud_update_buttons(), cpp_hud_update_buttons());
    case RS_HUD_BUTTON_ACTION: V(rs_hud_button_action(a[1] % 50 + 15), cpp_hud_button_action(a[1] % 50 + 15));
    case RS_HUD_PORTRAITS_HANDLE_CLICK: V(rs_hud_portraits_handle_click(), cpp_hud_portraits_handle_click());
    case RS_HUD_PORTRAIT_ACTION: V(rs_hud_portrait_action(a[1] % 20 + 18), cpp_hud_portrait_action(a[1] % 20 + 18));
    case RS_HUD_HOT_BUTTONS_HANDLE_CLICK: V(rs_hud_hot_buttons_handle_click(), cpp_hud_hot_buttons_handle_click());
    case RS_HUD_HOT_BUTTONS_DRAG: V(rs_hud_hot_buttons_drag(), cpp_hud_hot_buttons_drag());
    case RS_HUD_DEATH_TIMER_FRAME: {
        if (a[3] % 4 == 0)
            cur_character = NULL;
        R(rs_hud_death_timer_frame(key), cpp_hud_death_timer_frame(key));
    }
    case RS_HUD_CONFIRM_QUIT:
        mp_local_player = mps[0];   // the C++ reads its id without a test (multiplayer: always set)
        R(rs_hud_confirm_quit(key), cpp_hud_confirm_quit(key));
    case RS_HUD_CONFIRM_QUIT_CB: V(rs_hud_confirm_quit_cb(a[1] % 3), cpp_hud_confirm_quit_cb(a[1] % 3));
    case RS_HUD_DEATH_POPUP: V(rs_hud_death_popup(), cpp_death_popup());
    case RS_HUD_DRAW: V(rs_hud_draw(), cpp_hud_draw());
    case RS_HUD_PORTRAIT_GET_COLOR: {
        int n = a[1] % 7 - 1;
        if (rust)
            return rs_hud_portrait_get_color(n);
        Color c = cpp_hud_portrait_get_color(n);
        uint32_t u;
        memcpy(&u, &c, 4);
        return u;
    }
    case RS_HUD_DRAW_CAMERA_MODE: V(rs_hud_draw_camera_mode(), cpp_hud_draw_camera_mode());
    case RS_HUD_DRAW_CAMERA_FORCED_ICON: V(rs_hud_draw_camera_forced_icon(), cpp_hud_draw_camera_forced_icon());
    case RS_HUD_DRAW_HEALTH_BARS: V(rs_hud_draw_health_bars(), cpp_hud_draw_health_bars());
    case RS_HUD_DRAW_ANIMATED_ICONS: V(rs_hud_draw_animated_icons(), cpp_hud_draw_animated_icons());
    case RS_HUD_DRAW_HOT_BUTTONS: V(rs_hud_draw_hot_buttons(), cpp_hud_draw_hot_buttons());
    case RS_HUD_DRAW_GAME_OVER: V(rs_hud_draw_game_over(), cpp_draw_game_over());
    case RS_HUD_MP_DRAW_LOADING_STATUS: V(rs_hud_mp_draw_loading_status(), cpp_mp_draw_loading_status());
    case RS_HUD_GET_PANEL_HEIGHT: R(rs_hud_get_panel_height(), cpp_hud_get_panel_height());
    case RS_HUD_MOUSE_IN_PANEL: R(rs_hud_mouse_in_panel(a[1] % 1100, a[2] % 800), cpp_hud_mouse_in_panel(a[1] % 1100, a[2] % 800));
    case RS_HUD_DRAG_ICON_BEGIN: {
        int id = a[2] % 3 == 0 ? a[3] : a[3] % 60;
        V(rs_hud_drag_icon_begin(a[1] % 900, a[2] % 700, a[3] % 64, a[1] % 50, a[4] % 3, id),
          cpp_hud_drag_icon_begin(a[1] % 900, a[2] % 700, a[3] % 64, a[1] % 50, a[4] % 3, id));
    }
    case RS_HUD_DRAG_ICON_END: V(rs_hud_drag_icon_end(), cpp_hud_drag_icon_end());
    case RS_HUD_DRAG_ICON_DRAW: V(rs_hud_drag_icon_draw(), cpp_hud_drag_icon_draw());
    case RS_HUD_MODE_SET_5: V(rs_hud_mode_set_5(), cpp_hud_mode_set_5());
    case RS_HUD_PARTY_DEAD: V(rs_hud_party_dead(), cpp_hud_party_dead());
    case RS_HUD_DEAD_CLEAR_POPUPS: V(rs_hud_dead_clear_popups(), cpp_hud_dead_clear_popups());
    case RS_HUD_MODE_RESET: V(rs_hud_mode_reset(), cpp_hud_mode_reset());
    }
#undef R
#undef V
    return 0;
}

static log_t log_a, log_b;
static state_t st0, st_a, st_b;

int main(int argc, char **argv)
{
    long long cases = argc > 1 ? atoll(argv[1]) : 61000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], 0, 10) : 1;
    long long first = argc > 3 ? atoll(argv[3]) : 0;   // debugging: start at this case
    bool trace = getenv("HUD_DT_TRACE") != NULL;      // debugging: name each case on stderr before it runs
    static unsigned long long calls[RS_HUD_COUNT], diffs[RS_HUD_COUNT];
    world_alloc();
    static ui_button_def defs0[62];
    memcpy(defs0, hud_button_defs, sizeof defs0);
    long long total = 0;
    for (long long c = first; c < cases; c++) {
        int f = (int)(c % RS_HUD_COUNT);
        if (trace) {
            fprintf(stderr, "case %lld %s\n", c, names[f]);
            fflush(stderr);
        }
        case_seed = mix(seed * 1000003ull + (uint64_t)c);
        rng_s = case_seed;
        memcpy(hud_button_defs, defs0, sizeof defs0);
        world_build();
        int a[5];
        for (int k = 0; k < 5; k++)
            a[k] = (int)(rnd() & 0x7fffffff);
        Character *cur0 = cur_character;
        save_state(&st0);

        cur_log = &log_a; log_a.n = 0; call_no = 0;
        uint64_t ra = run(f, false, a);
        save_state(&st_a);

        load_state(&st0);
        cur_character = cur0;
        cur_log = &log_b; log_b.n = 0; call_no = 0;
        uint64_t rb = run(f, true, a);
        save_state(&st_b);
        cur_character = cur0;

        calls[f]++;
        bool d = ra != rb || log_a.n != log_b.n || memcmp(log_a.v, log_b.v, log_a.n * sizeof(uint64_t)) != 0 ||
                 memcmp(&st_a, &st_b, sizeof st_a) != 0;
        if (d) {
            if (diffs[f] < 3) {
                printf("case %lld %s: result %llx / %llx, log %d / %d", c, names[f], (unsigned long long)ra,
                       (unsigned long long)rb, log_a.n, log_b.n);
                int k = 0;
                while (k < log_a.n && k < log_b.n && log_a.v[k] == log_b.v[k])
                    k++;
                if (k < log_a.n || k < log_b.n)
                    printf(", first log difference at %d: %llx / %llx", k, k < log_a.n ? (unsigned long long)log_a.v[k] : 0ull,
                           k < log_b.n ? (unsigned long long)log_b.v[k] : 0ull);
                const unsigned char *pa = (const unsigned char *)&st_a, *pb = (const unsigned char *)&st_b;
                for (size_t o = 0; o < sizeof st_a; o++)
                    if (pa[o] != pb[o]) {
                        printf(", state byte %zu: %02x / %02x", o, pa[o], pb[o]);
                        break;
                    }
                printf("\n");
            }
            diffs[f]++;
            total++;
        }
    }
    for (int f = 0; f < RS_HUD_COUNT; f++)
        printf("  %-32s %llu calls %llu differences\n", names[f], calls[f], diffs[f]);
    printf("hud difftest total: %lld cases, %lld differences\n", cases, total);
    return total ? 1 : 0;
}
