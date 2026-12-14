// The differential test of the Rust port's gametarget module (2026-12-13, round 2; src/rust/notes/gametarget.md):
// all 23 functions of game/gametarget.cpp on random fake worlds, the C++ reference body (cpp_<name>, the unit compiled
// with RUST_GAMETARGET) against the Rust export (rs_<name>), with stand-ins for every game function the unit and the
// glue's shims call. Each stand-in logs its call (an id and the values it was given: numbers, float bits, the contents
// of the vectors and strings it was passed, world pointers) and answers from a hash of the case seed and the call's
// position in the log, so two sides that make the same calls in the same order get the same answers, and any other
// order shows. After each side the log, the return value and the whole fake world (records and globals) are kept; the
// world is written back before the other side runs. Built and run by tools/rust-gametarget-difftest.mjs. Not
// original code; no game files.
//
//   gametarget-difftest.exe CASES SEED
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include "engine/rust/gametarget_rust.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/key.h"
#include "vsdk/os/mouse.h"
#include "vsdk/gr/gr.h"
#include "vsdk/localize/localize.h"
#include "engine/ai/pathfinding.h"
#include "engine/gamesound/gamesound.h"
#include "engine/rendering/unnamed_render_scene_0x481680.h"
#include "levelscripts/conversation.h"
#include "levelscripts/savegame.h"
#include "summoner/summoner.h"
#include "summoner/gametarget.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_buysell.h"
#include "summoner/interface/new_inventory.h"
#include "summoner/interface/new_skill.h"
#include "summoner/interface/new_spell.h"
#include "experimental/experimental.h"

// ---- The call log and the answers ----------------------------------------------------------------------------------

static uint64_t case_seed;
static int call_no;
static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
// The answer to the current call: depends on the case, the call's position and the stand-in.
static uint64_t ans(int id) { return mix(case_seed * 0x9e3779b97f4a7c15ull + (uint64_t)call_no * 1000003u + (uint64_t)id); }
static int ans_int(int id, int n) { return (int)(ans(id) % (uint64_t)n); }
static bool ans_bool(int id, int pct) { return (int)(ans(id) % 100) < pct; }
static float ans_float(int id, float lo, float hi) { return lo + (hi - lo) * (float)((ans(id) >> 11) % 1000000) / 1000000.0f; }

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
static uint64_t pv(const void *p) { return (uint64_t)(uintptr_t)p; }
static uint64_t sh(const char *s)
{
    if (!s)
        return 0x5a5a;
    uint64_t h = 1469598103934665603ull;
    for (; *s; s++)
        h = (h ^ (unsigned char)*s) * 1099511628211ull;
    return h;
}
static void lv(const vector3 *v)
{
    if (!v) { lg(0xdead); return; }
    lg(fb(v->x)); lg(fb(v->y)); lg(fb(v->z));
}
// Every stand-in starts with this: the id goes into the log, and the call counts for the answers.
static void enter(int id)
{
    call_no++;
    lg(0x1000000ull + (uint64_t)id);
}

// ---- The fake world ---------------------------------------------------------------------------------------------

#define NCH 6
#define NIT 3
#define NCO 2
#define NLO 6
#define NFACE 8
#define NDOOR 3
#define NPL 4
struct world_t {
    alignas(16) unsigned char ch[NCH][sizeof(Character)];
    alignas(16) unsigned char it[NIT][sizeof(item_obj)];
    alignas(16) unsigned char co[NCO][sizeof(container)];
    alignas(16) unsigned char lo[NLO][sizeof(lobj)];
    lobj_render_state lrs[NLO];
    alignas(16) unsigned char door[NDOOR][sizeof(door_info)];
    alignas(16) unsigned char pl[NPL][sizeof(Player)];
    alignas(16) unsigned char mp[2][sizeof(mp_player)];
    char_info ci[3];
    item_info ii;
    ItemType ity;
    alignas(16) unsigned char mesh[2][256];   // vim stand-ins (center +0x50, radius +0x5c)
    alignas(16) unsigned char geom[NLO][sizeof(s3d_geometry)];
    s3d_face faces[NFACE];
    unsigned int input[3];
    vector3 eye, dir, hit, pos;
    int face;
    bool valid;
};
static world_t W;
static Character *CH(int i) { return (Character *)W.ch[i]; }
static obj *OB(int i)   // the objects: characters, items, containers
{
    if (i < NCH) return (obj *)W.ch[i];
    if (i < NCH + NIT) return (obj *)W.it[i - NCH];
    return (obj *)W.co[i - NCH - NIT];
}
#define NOBJ (NCH + NIT + NCO)
static lobj *LO(int i) { return (lobj *)W.lo[i]; }

// The globals the unit and the stand-ins touch (the game's own definitions are not linked: the test defines the
// stand-ins' and the build script generates the rest as zeroed stubs; all are saved and written back with the world).
struct gref { void *p; size_t n; };
#define G(v) { (void *)&(v), sizeof(v) }
static gref globals[] = {
    G(cur_character), G(party_list), G(living_list), G(obj_active_list), G(party_leader), G(game_flags), G(cur_level_index),
    G(hud_target_mode), G(game_camera), G(mp_local_player), G(lc_entries), G(lc_entry_count), G(exp_container_range_sq),
    G(levelrender_lobj_states), G(spells), G(ui_using_list_item), G(ui_using_list_item_entry), G(ui_using_equipped_item),
    G(ui_using_equipped_slot), G(ui_pending_use_skill), G(world_mouse_target_handle), G(world_last_click_pos),
    G(cursor_spot_target_bm), G(cursor_spot_invalid_bm), G(levelrender_draw_chain_marker), G(party_gold), G(level_s3d),
    G(world_mouse_auto_turn), G(world_tint_enemy), G(world_tint_party), G(world_hover_tint), G(world_tint_gold),
    G(chain_attack_timer), G(gold_highlight_timer), G(world_pick_portrait_clicked), G(world_hover_portrait_character),
    G(world_interact_kind), G(world_hover_object), G(world_interact_object), G(gold_highlight_handle), G(world_click_handled),
    G(world_pick_filter), G(world_pick_lobj_counter), G(W),
};
#define NG (int)(sizeof globals / sizeof globals[0])
static size_t gtotal()
{
    size_t t = 0;
    for (int i = 0; i < NG; i++)
        t += globals[i].n;
    return t;
}
static void gsave(unsigned char *b)
{
    for (int i = 0; i < NG; i++) { memcpy(b, globals[i].p, globals[i].n); b += globals[i].n; }
}
static void grestore(const unsigned char *b)
{
    for (int i = 0; i < NG; i++) { memcpy(globals[i].p, b, globals[i].n); b += globals[i].n; }
}
// The first differing global (index, offset), or -1.
static int gdiff(const unsigned char *a, const unsigned char *b, size_t *off)
{
    for (int i = 0; i < NG; i++) {
        if (memcmp(a, b, globals[i].n)) {
            size_t o = 0;
            while (a[o] == b[o]) o++;
            *off = o;
            return i;
        }
        a += globals[i].n;
        b += globals[i].n;
    }
    return -1;
}
static const char *gname(int i)
{
    static const char *names[] = {
        "cur_character", "party_list", "living_list", "obj_active_list", "party_leader", "game_flags", "cur_level_index",
        "hud_target_mode", "game_camera", "mp_local_player", "lc_entries", "lc_entry_count", "exp_container_range_sq",
        "levelrender_lobj_states", "spells", "ui_using_list_item", "ui_using_list_item_entry", "ui_using_equipped_item",
        "ui_using_equipped_slot", "ui_pending_use_skill", "world_mouse_target_handle", "world_last_click_pos",
        "cursor_spot_target_bm", "cursor_spot_invalid_bm", "levelrender_draw_chain_marker", "party_gold", "level_s3d",
        "world_mouse_auto_turn", "world_tint_enemy", "world_tint_party", "world_hover_tint", "world_tint_gold",
        "chain_attack_timer", "gold_highlight_timer", "world_pick_portrait_clicked", "world_hover_portrait_character",
        "world_interact_kind", "world_hover_object", "world_interact_object", "gold_highlight_handle",
        "world_click_handled", "world_pick_filter", "world_pick_lobj_counter", "W",
    };
    return i >= 0 && i < (int)(sizeof names / sizeof names[0]) ? names[i] : "?";
}

// ---- Stand-ins for the game (ids in order) ------------------------------------------------------------------------

static uint64_t rng_state;
static uint64_t rnd() { rng_state = rng_state * 6364136223846793005ull + 1442695040888963407ull; return mix(rng_state); }
static int rint_(int n) { return (int)(rnd() % (uint64_t)n); }
static float rfl(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() % 1000000) / 1000000.0f; }
static bool rb(int pct) { return rint_(100) < pct; }

static Character *pick_char(int id) { return ans_bool(id, 15) ? NULL : CH(ans_int(id + 500, NCH)); }

bool Character::is_enemy(Character *c) { enter(1); lg(pv(this)); lg(pv(c)); return ans_bool(1, 60); }
Character *living_from_handle(int h) { enter(2); lg(h); return pick_char(2); }
obj *obj_from_handle(int h) { enter(3); lg(h); return ans_bool(3, 20) ? NULL : OB(ans_int(503, NOBJ)); }
Player *player_from_handle(int h) { enter(4); lg(h); return ans_bool(4, 20) ? NULL : (Player *)W.pl[ans_int(504, NPL)]; }
bool Player::is_leader() { enter(5); lg(pv(this)); return ans_bool(5, 30); }
int ai_state::add_attack(Character *t, int prio) { enter(6); lg(pv(this)); lg(pv(t)); lg(prio); return 0; }
void combat_mode_set(bool on) { enter(7); lg(on); }
int game_play_sound(int h, float vol, float pan, int unused, int group) { enter(8); lg(h); lg(fb(vol)); lg(fb(pan)); lg(unused); lg(group); return 0; }
int sound_play_2d(int s, float vol) { enter(9); lg(s); lg(fb(vol)); return 0; }
bool conversation_controller::is_idle() { enter(10); return ans_bool(10, 80); }
bool ai_state::is_mode(int mode, int sub) { enter(11); lg(pv(this)); lg(mode); lg(sub); return ans_bool(11, 30); }
float Character::size_radius() { enter(12); lg(pv(this)); return ans_float(12, 0.2f, 3.0f); }
float Character::shown_height() { enter(13); lg(pv(this)); return ans_float(13, 0.5f, 6.0f); }
bool conversation::has_speaker(const char *name) { enter(14); lg(sh(name)); return ans_bool(14, 60); }
shopkeeper *level_shopkeeper_find(const char *name) { enter(15); lg(sh(name)); return ans_bool(15, 50) ? NULL : (shopkeeper *)&W; }
bool GameTimer::valid() { enter(16); lg(pv(this)); lg(value); return ans_bool(16, 70); }
bool GameTimer::elapsed() { enter(17); lg(pv(this)); lg(value); return ans_bool(17, 40); }
void GameTimer::SetTimeout(int ms) { enter(18); lg(pv(this)); lg(ms); value = 1000 + ms; }
void ui_apply_pulse_rgb(float *r, float *g, float *b, float off)
{
    enter(19); lg(fb(*r)); lg(fb(*g)); lg(fb(*b)); lg(fb(off));
    *r = ans_float(19, 0.0f, 1.0f); call_no++; *g = ans_float(19, 0.0f, 1.0f); call_no++; *b = ans_float(19, 0.0f, 1.0f);
}
void hover_tint_set_object(obj *o, float r, float g, float b) { enter(20); lg(pv(o)); lg(fb(r)); lg(fb(g)); lg(fb(b)); }
void hover_tint_set_character(lobj *l, float r, float g, float b) { enter(21); lg(pv(l)); lg(fb(r)); lg(fb(g)); lg(fb(b)); }
void ai_service_request(ai_service_req *req)
{
    enter(22); lg(req->type);
    lg(req->type == 4 || req->type == 5 ? req->_unk08 : req->_unk04);   // only the field each request sets
}
void mp_send_container_open(int id, int handle) { enter(23); lg(id); lg(handle); }
void interface_set_screen(int id, void *arg) { enter(24); lg(id); lg(arg ? pv(*(void **)arg) : 0); }
float fog_get_far_current() { enter(25); return ans_float(25, 10.0f, 200.0f); }
int lobj_raycast_draw_lists(lobj_ray *ray, lobj_hit *hit, int *index, bool *blocked, bool attach_only)
{
    enter(26); lv(&ray->start); lv(&ray->dir); lg(fb(ray->_unk18)); lg(ray->flags); lg(ray->require_flags);
    lg(ray->exclude_flags); lg(fb(ray->min_radius)); lg(*index); lg(*blocked); lg(attach_only);
    // At most a few hits, then none (the caller loops while there are hits).
    bool h = *index < 4 && ans_bool(26, 75);
    hit->num_hits = h;
    hit->t = ans_float(526, 0.0f, 1.2f);
    hit->face = ans_int(626, NLO);
    hit->_unk28 = (int)(intptr_t)&W.faces[ans_int(726, NFACE)] + (ans_bool(826, 10) ? 4 : 0);
    (*index)++;
    *blocked = ans_bool(926, 50);
    return hit->num_hits;
}
lobj *lobj_from_index(int i) { enter(27); lg(i); return LO(((unsigned)i) % NLO); }
bool ai_state::is_traveling_sub1() { enter(28); lg(pv(this)); return ans_bool(28, 30); }
void ai_state::go_idle() { enter(29); lg(pv(this)); }
void gr_get_clip(int *x, int *y, int *w, int *h)
{
    enter(30); *x = ans_int(30, 50); *y = ans_int(130, 50); *w = 320 + ans_int(230, 400); *h = 200 + ans_int(330, 300);
}
void gr_screen_to_world_ray(ix_ray *out, float sx, float sy)
{
    enter(31); lg(fb(sx)); lg(fb(sy));
    out->origin = vector3(sx * 0.01f, 5.0f, sy * 0.01f);
    out->dir = vector3(ans_float(31, -1, 1), ans_float(131, -1, 0), ans_float(231, -1, 1));
}
bool interface_mouse_over_panel() { enter(32); return ans_bool(32, 15); }
bool obj::is_living() { enter(33); lg(pv(this)); return type == 4 || type == 5 || type == 7 || type == 9; }
bool obj::is_dead_type() { enter(34); lg(pv(this)); return type == 6 || type == 8 || type == 10; }
bool Character::is_mount() { enter(35); lg(pv(this)); return ans_bool(35, 15); }
bool door_in_use_range(Character *c, lobj *l) { enter(36); lg(pv(c)); lg(pv(l)); return ans_bool(36, 60); }
void party_teleport_to(vector3 *pos, int layer) { enter(37); lv(pos); lg(layer); }
int lobj::pick_layer(const vector3 *pos, int r) { enter(38); lg(pv(this)); lv(pos); lg(r); return ans_int(38, 3); }
void ui_input_lock() { enter(39); }
void world_use_item_at_point(party_inventory_entry *e, void *point, int arg) { enter(40); lg(pv(e)); lv((vector3 *)point); lg(arg); }
void world_use_item_on_object(party_inventory_entry *e, Character *o) { enter(41); lg(pv(e)); lg(pv(o)); }
void world_use_equipped_item_on_object(int slot, Character *o) { enter(42); lg(slot); lg(pv(o)); }
void character_cast_at_point(int spell, vector3 *pos, int layer, int prio, Character *c) { enter(43); lg(spell); lv(pos); lg(layer); lg(prio); lg(pv(c)); }
void character_use_skill_on(int spell, Character *t, int prio, Character *u) { enter(44); lg(spell); lg(pv(t)); lg(prio); lg(pv(u)); }
bool character_use_skill(int skill, void *t, Character *u) { enter(45); lg(skill); lg(pv(t)); lg(pv(u)); return false; }
void party_select_member(Player *p) { enter(46); lg(pv(p)); }
void mp_broadcast_container_gold(int id, int handle) { enter(47); lg(id); lg(handle); }
void hud_show_message(const char *text) { enter(48); lg(sh(text)); }
void hud_show_chain_message(const char *text) { enter(49); lg(sh(text)); }
void item_obj_pickup(item_obj *it, int flag) { enter(50); lg(pv(it)); lg(flag); }
void feedback_play(int species, int event, const vector3 *pos) { enter(51); lg(species); lg(event); lv(pos); }
void mp_send_it_rqst(Player *p) { enter(52); lg(pv(p)); }
void shop_set_shopkeeper_from_char(void *c) { enter(53); lg(pv(c)); }
bool ix_ray_plane(ix_ray *ray, plane *pl, vector3 *out)
{
    enter(54); lv(&ray->origin); lv(&ray->dir); lv(&pl->normal); lg(fb(pl->d));
    // Near the origin of the world (the characters stand within a few units of it), so short walks happen too.
    out->x = ray->origin.x * 0.1f + ray->dir.x * (pl->d * 0.01f + 0.5f);
    out->y = ray->origin.y * 0.1f + pl->normal.y * 0.5f;
    out->z = ray->origin.z * 0.1f - ray->dir.z * (pl->d * 0.01f + 0.25f);
    return ans_bool(54, 70);
}
void vector3::normalize()
{
    enter(55); lv(this);
    double l = sqrt((double)x * x + (double)y * y + (double)z * z) + 1e-3;
    x = (float)(x / l); y = (float)(y / l); z = (float)(z / l);
}
void vector3::normalize_safe()
{
    enter(56); lv(this);
    double l = sqrt((double)x * x + (double)y * y + (double)z * z);
    if (l == 0) { x = 1; y = 0; z = 0; return; }
    x = (float)(x / l); y = (float)(y / l); z = (float)(z / l);
}
int mouse_time_since_press(int b) { enter(57); lg(b); return ans_int(57, 9); }
void Character::ai_travel_offset(vector3 offset) { enter(58); lg(pv(this)); lv(&offset); }
void gr_get_eye(vector3 *pos, matrix *orient)
{
    enter(59); *pos = vector3(ans_float(59, -50, 50), ans_float(159, 2, 30), ans_float(259, -50, 50));
    memset(orient, 0, sizeof *orient);
}
void gr_get_view_fov(float *h, float *v) { enter(60); *h = ans_float(60, 20, 120); *v = ans_float(160, 20, 120); }
bool pf_point_is_navigable(const vector3 *pos, int size, int layer) { enter(61); lv(pos); lg(size); lg(layer); return ans_bool(61, 70); }
bool pf_find_nearest_navigable_point(vector3 *pos, int size, int layer)
{
    enter(62); lv(pos); lg(size); lg(layer); pos->x += 0.25f; pos->z -= 0.5f; return ans_bool(62, 70);
}
bool avoid_point_blocked(const vector3 *pos, int layer, int size) { enter(63); lv(pos); lg(layer); lg(size); return ans_bool(63, 20); }
bool ui_get_pick_world_override(vector3 *pos)
{
    enter(64); if (!ans_bool(64, 50)) return false;
    *pos = vector3(ans_float(164, -20, 20), ans_float(264, -2, 2), ans_float(364, -20, 20));
    return true;
}
bool ui_get_pick_screen_override(float *x, float *y)
{
    enter(65); if (!ans_bool(65, 50)) return false;
    *x = ans_float(165, 0.2f, 4.0f); *y = ans_float(265, 0.2f, 4.0f);
    return true;
}
int lobj_face_get_surface(int lobj_index, int face) { enter(66); lg(lobj_index); lg(face); return ans_int(66, 5); }
bool Character::has_line_of_sight_to_point(vector3 *p) { enter(67); lg(pv(this)); lv(p); return ans_bool(67, 70); }
void place_ground_decal(int bm, vector3 *pos, float yaw, float w, float h) { enter(68); lg(bm); lv(pos); lg(fb(yaw)); lg(fb(w)); lg(fb(h)); }
bool Character::has_status(int id) { enter(69); lg(pv(this)); lg(id); return ans_bool(69, 20); }
int Character::get_team() { enter(70); lg(pv(this)); return ans_int(70, 5); }
char *Character::get_name() { enter(71); lg(pv(this)); return ans_bool(71, 20) ? NULL : name; }
bool ai_state::can_backstab_target(Character *t) { enter(72); lg(pv(this)); lg(pv(t)); return ans_bool(72, 50); }
float distance(const vector3 *a, const vector3 *b)
{
    enter(73); lv(a); lv(b);
    double dx = a->x - b->x, dy = a->y - b->y, dz = a->z - b->z;
    return (float)sqrt(dx * dx + dy * dy + dz * dz);
}
bool Character::find_overlap(vector3 *mv, int unused, bool relative) { enter(74); lg(pv(this)); lv(mv); lg(unused); lg(relative); return ans_bool(74, 20); }
bool ai_state::is_combat_e_or_sneak_attack() { enter(75); lg(pv(this)); return ans_bool(75, 50); }
void Character::ai_add_goal9(vector3 *pos, int layer, int prio, bool a) { enter(76); lg(pv(this)); lv(pos); lg(layer); lg(prio); lg(a); }
bool lobj_is_door(lobj *l) { enter(77); lg(pv(l)); return ans_bool(77, 50); }
void savegame::two_stage_get(bool *open, bool *locked, lobj *o) { enter(78); lg(pv(o)); *open = ans_bool(78, 50); *locked = ans_bool(178, 60); }
void savegame::two_stage_set(bool open, bool locked, lobj *o) { enter(79); lg(open); lg(locked); lg(pv(o)); }
door_info *door_from_lobj(lobj *l) { enter(80); lg(pv(l)); return (door_info *)W.door[ans_int(80, NDOOR)]; }
int party_inventory_find_type(ItemType *t) { enter(81); lg(pv(t)); return ans_bool(81, 30) ? 2 : -1; }
int character_find_equipped_type(Character *c, ItemType *t) { enter(82); lg(pv(c)); lg(pv(t)); return ans_bool(82, 20) ? 1 : -1; }
bool door_toggle_state(lobj *l, bool force) { enter(83); lg(pv(l)); lg(force); return ans_bool(83, 50); }
bool lobj_door_is_open(lobj *l, float f) { enter(84); lg(pv(l)); lg(fb(f)); return ans_bool(84, 50); }
void door_find_by_mesh(int id, int lobj_index, int open) { enter(85); lg(id); lg(lobj_index); lg(open); }
int lc_find_by_name(const char *name) { enter(86); lg(sh(name)); return ans_int(86, 4); }
char level_script_use(const char *name) { enter(87); lg(sh(name)); return 0; }
void lc_entry_mark_used(int i) { enter(88); lg(i); lc_entries[i].flags |= 1; }
void party_inventory_add_by_name(const char *name, int count, int charges, int sort) { enter(89); lg(sh(name)); lg(count); lg(charges); lg(sort); }
char *localize_item_name(const char *name) { enter(90); lg(sh(name)); static char b[64]; snprintf(b, sizeof b, "<%s>", name); return b; }
char *localize_string_or_invalid(char **p) { enter(91); lg(pv(p)); static char s[] = "Kick"; return s; }
void ui_message_box_show(const char *title, const char *text, int x, int y, int n, char **buttons, void (*cb)(int), int flags)
{
    enter(92); lg(sh(title)); lg(sh(text)); lg(x); lg(y); lg(n); lg(sh(buttons[0])); lg(pv((void *)cb)); lg(flags);
}
bool game_is_paused() { enter(93); return ans_bool(93, 15); }
int conversation_begin(const char *name, Character *c) { enter(94); lg(sh(name)); lg(pv(c)); return 0; }
bool key_is_down(int key) { enter(95); lg(key); return ans_bool(95, 25); }
int character_get_chain_skill(Player *p, int slot) { enter(96); lg(pv(p)); lg(slot); return ans_bool(96, 25) ? SKILL_NONE : 3 + ans_int(196, 10); }
float living_combat::chain_check_window(int skill)
{
    enter(97); lg(pv(this)); lg(skill);
    static const float w[] = { 0.0f, -100.0f, 100.0f, -1.5f, 2.5f, 0.0f };
    return w[ans_int(97, 6)];
}
void character_cycle_default_chain(Player *p) { enter(98); lg(pv(p)); }
float ix_point_linesegment(const vector3 *p, const vector3 *a, const vector3 *b, vector3 *closest)
{
    enter(99); lv(p); lv(a); lv(b);
    float t = ans_float(99, 0.0f, 1.0f);
    *closest = vector3(a->x + (b->x - a->x) * t, a->y + (b->y - a->y) * t, a->z + (b->z - a->z) * t);
    if (ans_bool(199, 60))   // often near the point, so the radius tests decide
        *closest = vector3(p->x + ans_float(299, -1.5f, 1.5f), p->y + ans_float(399, -1.5f, 1.5f), p->z + ans_float(499, -1.5f, 1.5f));
    return 0.0f;
}
int exp_ini_int(const char *section, const char *key, int def) { return (int)(case_seed & 1); }
void exp_log(const char *fmt, ...) {}

// The unit's public names, as the C++ bodies call them: the C++ (the glue's own definitions are renamed away).
void world_pick_set_skill_filter(int skill) { cpp_world_pick_set_skill_filter(skill); }
void world_pick_clear_filter() { cpp_world_pick_clear_filter(); }
void party_order_attack(Character *t) { cpp_party_order_attack(t); }
int character_can_talk_to(Character *npc) { return cpp_character_can_talk_to(npc); }
void world_tint_gold_object() { cpp_world_tint_gold_object(); }
void world_hover_tint_object(obj *o, float r, float g, float b) { cpp_world_hover_tint_object(o, r, g, b); }
void object_open_pickup(obj *o) { cpp_object_open_pickup(o); }
int world_pick_lobj(vector3 *a, vector3 *b, vector3 *c, int *d) { return cpp_world_pick_lobj(a, b, c, d); }
void world_pick_reset() { cpp_world_pick_reset(); }
void world_pick_debug_hook(lobj *l, int face) { cpp_world_pick_debug_hook(l, face); }
void world_mouse_frame(unsigned int *input, vector3 *eye) { cpp_world_mouse_frame(input, eye); }
void world_hover_tint_character(lobj *l, float r, float g, float b) { cpp_world_hover_tint_character(l, r, g, b); }
void world_pick_under_mouse(vector3 *e, vector3 *d, vector3 *o, unsigned int *i) { cpp_world_pick_under_mouse(e, d, o, i); }
int world_mouse_hover_target(unsigned int *i, lobj *l, lobj *d, int f, vector3 *h, obj *p, Character *t, bool *v)
{
    return cpp_world_mouse_hover_target(i, l, d, f, h, p, t, v);
}
bool world_pick_ground_point(int a, int b, lobj *l, int f, vector3 *p, bool c) { return cpp_world_pick_ground_point(a, b, l, f, p, c); }
void world_click_move(unsigned int *i, vector3 *p, lobj *l) { cpp_world_click_move(i, p, l); }
void object_try_unlock_or_open(lobj *l) { cpp_object_try_unlock_or_open(l); }
void container_examine(lobj *l) { cpp_container_examine(l); }
void player_talk_to(Character *npc) { cpp_player_talk_to(npc); }
obj *pick_test_character(vector3 *hit) { return cpp_pick_test_character(hit); }
void chain_attack_select(unsigned int *input) { cpp_chain_attack_select(input); }
void object_use_container() { cpp_object_use_container(); }
void hud_set_timed_highlight(int handle) { cpp_hud_set_timed_highlight(handle); }

// ---- A random world ---------------------------------------------------------------------------------------------

static vector3 rv(float r) { return vector3(rfl(-r, r), rfl(-r * 0.2f, r * 0.2f), rfl(-r, r)); }
static void build_world()
{
    memset(&W, 0, sizeof W);
    static const int ch_types[] = { 7, 7, 4, 5, 9, 6 };
    // Characters: types, positions near the origin, flags, hp, names, info.
    for (int i = 0; i < NCH; i++) {
        Character *c = CH(i);
        // Never 3 or 11: pick_test_character reads those as an item / container (the game keeps types and classes apart).
        static const int any_types[] = { 0, 1, 2, 4, 5, 6, 7, 8, 9, 10 };
        c->type = rb(80) ? ch_types[i] : any_types[rint_(10)];
        c->pos = rv(rb(80) ? 6.0f : 30.0f);
        c->centre_offset = vector3(0, rfl(0, 2), 0);
        c->handle = 100 + i;
        c->obj_flags = rb(85) ? 3 : rint_(8);
        c->net_handle = 200 + i;
        c->flags = rb(60) ? 0 : (unsigned)(rnd() & 0x1ff);
        c->ai.flags = rb(70) ? 0 : (unsigned)(rnd() & 7);
        c->ai.target = rb(50) ? -1 : 100 + rint_(NCH);
        c->hp = rb(80) ? rfl(1, 100) : (rb(50) ? 0.0f : -5.0f);
        c->info = &W.ci[rint_(3)];
        if (rb(80))
            snprintf(c->name, 16, "npc%d", rint_(5));
        c->combat.chain_count = rint_(9);
    }
    for (int i = 0; i < 3; i++) {
        W.ci[i].name = i == 0 ? "Joseph" : i == 1 ? "Flece" : "Guard";
        W.ci[i].species = i;
        W.ci[i].size = i;
    }
    // The living list: a circle through some characters.
    Character *ll = (Character *)&living_list;
    Character *prev = ll;
    for (int i = 0; i < NCH; i++)
        if (rb(70)) { prev->live_next = CH(i); prev = CH(i); }
    prev->live_next = ll;
    // Items and containers.
    for (int i = 0; i < NIT; i++) {
        item_obj *it = (item_obj *)W.it[i];
        it->type = rb(85) ? 3 : 11;
        it->pos = rv(rb(70) ? 3.5f : 20.0f);
        it->handle = 300 + i;
        it->obj_flags = rb(85) ? 3 : rint_(8);
        it->net_handle = 400 + i;
        it->item = &W.ii;
        it->count = 1 + rint_(500);
    }
    W.ii.type = &W.ity;
    W.ity.mesh = (vim *)W.mesh[0];
    vector3 ctr(rfl(-1, 1), rfl(0, 1), rfl(-1, 1));
    memcpy(W.mesh[0] + 0x50, &ctr, sizeof ctr);
    float rad = rfl(0.2f, 3.0f);
    memcpy(W.mesh[0] + 0x5c, &rad, 4);
    for (int i = 0; i < NCO; i++) {
        container *co = (container *)W.co[i];
        co->type = rb(85) ? 11 : 3;
        co->pos = rv(rb(70) ? 3.5f : 20.0f);
        co->handle = 500 + i;
        co->obj_flags = rb(80) ? 3 : rint_(8);
        co->net_handle = 600 + i;
        co->user = rb(70) ? -1 : 1;
        co->lock = rb(60) ? 0.0f : rfl(-1, 2);
        if (co->type == 3) {   // read as an item_obj too
            ((item_obj *)co)->item = &W.ii;
        }
    }
    // The active object list: a circle through all objects in a random order.
    obj *ol = &obj_active_list;
    obj *op = ol;
    int order[NOBJ];
    for (int i = 0; i < NOBJ; i++) order[i] = i;
    for (int i = NOBJ - 1; i > 0; i--) { int j = rint_(i + 1); int t = order[i]; order[i] = order[j]; order[j] = t; }
    for (int i = 0; i < NOBJ; i++)
        if (rb(85)) { op->next = OB(order[i]); op = OB(order[i]); }
    op->next = ol;
    // Level objects, their render states, geometry, faces, doors.
    for (int i = 0; i < NLO; i++) {
        lobj *l = LO(i);
        static char names[NLO][16];
        snprintf(names[i], 16, "box%d", i);
        l->name = names[i];
        l->mesh = (s3d_geometry *)W.geom[i];
        l->mesh->faces = &W.faces[rint_(3)];
        l->flags = (unsigned)(rnd() & 0x5c0) | (rb(40) ? 0x100 : 0);
        l->pos = rv(rb(70) ? 4.0f : 20.0f);
        W.lrs[i].flags = rb(70) ? 0xff0 : (unsigned)(rnd() & 0xfff);
    }
    level_s3d.meshes = LO(0);
    levelrender_lobj_states = W.lrs;
    for (int i = 0; i < NDOOR; i++) {
        door_info *d = (door_info *)W.door[i];
        d->lock = rb(50) ? 0.0f : rfl(0.1f, 1.0f);
        d->_unk5c = rb(50) ? 0 : 0x1234 + i;
    }
    // The party: a circle of Players.
    Player *pl = &party_list;
    Player *pp = pl;
    for (int i = 0; i < NPL; i++) {
        Player *p = (Player *)W.pl[i];
        p->handle = rb(80) ? 100 + i : 999;
        p->flags = (unsigned)(rnd() & 0xf);
        p->mp_owner = rb(50) ? (mp_player *)W.mp[0] : (mp_player *)W.mp[1];
        p->default_chain = rint_(4);
        if (rb(85)) { pp->next = p; pp = p; }
    }
    pp->next = pl;
    party_leader = (Player *)W.pl[0];
    ((mp_player *)W.mp[0])->flags = rint_(2);
    ((mp_player *)W.mp[0])->id = 7;
    mp_local_player = rb(70) ? NULL : (mp_player *)W.mp[0];
    cur_character = CH(rb(80) ? 0 : rint_(NCH));
    game_flags = rb(70) ? 1 : (int)(rnd() & 0x103);
    cur_level_index = rb(85) ? 7 : (rb(50) ? 4 : 0x1d);
    hud_target_mode = rint_(4) - 1;
    game_camera.flags = (unsigned)(rnd() & 3);
    game_camera.elevation = rfl(0, 9);
    game_camera.view_pos = vector3(rfl(-10, 10), rfl(5, 20), rfl(-10, 10));
    game_camera.wanted_dir = vector3(0, 0, 0);
    // lc entries.
    lc_entry_count = rint_(5);
    for (int i = 0; i < 5; i++) {
        lc_entries[i].object = LO(rint_(NLO));
        snprintf(lc_entries[i].name, sizeof lc_entries[i].name, "%s", rb(30) ? "gold" : rb(80) ? "Healing Potion" : "");
        lc_entries[i].flags = rint_(2);
        lc_entries[i].gold = rint_(4) - 1;
    }
    exp_container_range_sq = rb(80) ? 25.0f : rfl(1, 100);
    for (int s = 0; s < 0x50; s++) {
        spells[s].distance = rfl(1, 20);
        spells[s].flags = (unsigned)(rnd() & 3);
        spells[s].damage_type = rint_(3) - 1;
    }
    ui_using_list_item = rb(20);
    ui_using_list_item_entry = (party_inventory_entry *)&W.ity;
    ui_using_equipped_item = rb(20);
    ui_using_equipped_slot = rint_(10);
    ui_pending_use_skill = rb(10) ? -1 : rb(30) ? (int[]){ 3, 5, 0xb, 0x45 }[rint_(4)] : rint_(0x50);
    cursor_spot_target_bm = 11;
    cursor_spot_invalid_bm = 12;
    world_mouse_target_handle = -1;
    world_mouse_auto_turn = rb(80);
    chain_attack_timer.value = rint_(3) - 1;
    gold_highlight_timer.value = rint_(3) - 1;
    world_pick_portrait_clicked = rb(30);
    world_hover_portrait_character = rb(80) ? NULL : CH(rint_(NCH));
    world_interact_kind = rb(70) ? 0 : rint_(6);
    world_hover_object = OB(rint_(NOBJ));
    world_interact_object = LO(rint_(NLO));
    gold_highlight_handle = 300 + rint_(3);
    world_click_handled = rb(50);
    world_pick_filter = rb(50) ? NULL : world_pick_skill26_filter;
    world_pick_lobj_counter = rint_(4);
    // Objects and characters often within a few units of the current character (the hover and talk distances).
    for (int i = 0; i < NOBJ; i++)
        if (OB(i) != (obj *)cur_character && rb(50))
            OB(i)->pos = vector3(cur_character->pos.x + rfl(-3.5f, 3.5f), cur_character->pos.y + rfl(-0.6f, 0.6f),
                                 cur_character->pos.z + rfl(-3.5f, 3.5f));
    // The localized texts the unit reads (XSTR ids), English.
    static char *texts[1000];
    if (!texts[213]) {
        texts[213] = (char *)"Ok"; texts[215] = (char *)"Chain "; texts[223] = (char *)"Picked up %d Gold";
        texts[623] = (char *)"Unlocked!"; texts[624] = (char *)"Locked, Cannot Pick"; texts[625] = (char *)"Cannot be opened from here";
        texts[626] = (char *)"Locked"; texts[627] = (char *)"Need item to use"; texts[628] = (char *)"Can't use";
        texts[629] = (char *)"Cannot be closed"; texts[630] = (char *)"Cannot be opened"; texts[631] = (char *)"Examine";
        texts[632] = (char *)"Nothing!"; texts[633] = (char *)"Found %d %s!"; texts[634] = (char *)"Found %s!";
        texts[635] = (char *)"Chain %d"; texts[636] = (char *)"Too slow!"; texts[637] = (char *)"Too fast!";
        texts[638] = (char *)"Container is currently in use";
    }
    memcpy(localize_strings, texts, sizeof texts);
    // Inputs.
    static const unsigned int bits[] = { 0, 1, 4, 8, 0x10, 0x14, 0x40000000, 0x80000000, 0xc };
    W.input[0] = bits[rint_(9)] | (rb(20) ? bits[rint_(9)] : 0);
    W.input[1] = rint_(800);
    W.input[2] = rint_(600);
    W.eye = vector3(rfl(-5, 5), rfl(5, 15), rfl(-5, 5));
    W.dir = vector3(rfl(-1, 1), rfl(-1, 0), rfl(-1, 1));
    W.hit = rv(10);
    W.pos = rv(rb(70) ? 8.0f : 20.0f);
    W.face = rint_(NFACE);
    W.valid = rb(50);
}

// ---- One case -------------------------------------------------------------------------------------------------------

#define NF RS_GAMETARGET_COUNT
static const char *fnames[NF] = {
    "world_pick_set_skill_filter", "world_pick_clear_filter", "party_order_attack", "character_can_talk_to",
    "world_tint_gold_object", "world_hover_tint_object", "object_open_pickup", "world_pick_lobj", "world_pick_reset",
    "world_pick_debug_hook", "world_mouse_frame", "world_hover_tint_character", "world_pick_under_mouse",
    "world_mouse_hover_target", "world_pick_ground_point", "world_click_move", "object_try_unlock_or_open",
    "container_examine", "player_talk_to", "pick_test_character", "chain_attack_select", "object_use_container",
    "hud_set_timed_highlight",
};

// Runs function f on one side with the case's arguments (drawn from the world); returns the result as a number.
static uint64_t run(int f, bool rust, uint64_t a0, uint64_t a1)
{
    float fr = W.pos.x, fg = W.pos.y, fbb = W.pos.z;
    obj *o = OB((int)(a0 % NOBJ));
    Character *c = CH((int)(a0 % NCH));
    lobj *l = LO((int)(a1 % NLO));
    lobj *l2 = (a1 >> 8) % 3 == 0 ? NULL : LO((int)((a1 >> 4) % NLO));
    obj *picked = (a0 >> 8) % 4 == 0 ? NULL : OB((int)((a0 >> 12) % NOBJ));
    // As world_mouse_frame passes them: the target is the picked object when that is a living or dead character.
    Character *target = picked && (picked->type == 4 || picked->type == 5 || picked->type == 7 || picked->type == 9
                                   || picked->type == 6 || picked->type == 8 || picked->type == 10) ? (Character *)picked : NULL;
    switch (f) {
    case 0: rust ? rs_world_pick_set_skill_filter((a0 & 1) ? 0x26 : (int)(a0 % 0x40)) : cpp_world_pick_set_skill_filter((a0 & 1) ? 0x26 : (int)(a0 % 0x40)); return 0;
    case 1: rust ? rs_world_pick_clear_filter() : cpp_world_pick_clear_filter(); return 0;
    case 2: rust ? rs_party_order_attack(c) : cpp_party_order_attack(c); return 0;
    case 3: return rust ? rs_character_can_talk_to(c) : cpp_character_can_talk_to(c);
    case 4: rust ? rs_world_tint_gold_object() : cpp_world_tint_gold_object(); return 0;
    case 5: rust ? rs_world_hover_tint_object(picked, fr, fg, fbb) : cpp_world_hover_tint_object(picked, fr, fg, fbb); return 0;
    case 6: rust ? rs_object_open_pickup(o) : cpp_object_open_pickup(o); return 0;
    case 7: return (uint32_t)(rust ? rs_world_pick_lobj(&W.eye, &W.dir, &W.hit, &W.face) : cpp_world_pick_lobj(&W.eye, &W.dir, &W.hit, &W.face));
    case 8: rust ? rs_world_pick_reset() : cpp_world_pick_reset(); return 0;
    case 9: rust ? rs_world_pick_debug_hook(l, W.face) : cpp_world_pick_debug_hook(l, W.face); return 0;
    case 10: rust ? rs_world_mouse_frame(W.input, &W.eye) : cpp_world_mouse_frame(W.input, &W.eye); return 0;
    case 11: rust ? rs_world_hover_tint_character(l, fr, fg, fbb) : cpp_world_hover_tint_character(l, fr, fg, fbb); return 0;
    case 12: rust ? rs_world_pick_under_mouse(&W.eye, &W.dir, &W.hit, W.input) : cpp_world_pick_under_mouse(&W.eye, &W.dir, &W.hit, W.input); return 0;
    case 13: return (uint32_t)(rust ? rs_world_mouse_hover_target(W.input, l, l2, W.face, &W.hit, picked, target, &W.valid)
                                    : cpp_world_mouse_hover_target(W.input, l, l2, W.face, &W.hit, picked, target, &W.valid));
    case 14: return rust ? rs_world_pick_ground_point(11, 12, l, W.face, &W.pos, a0 & 1) : cpp_world_pick_ground_point(11, 12, l, W.face, &W.pos, a0 & 1);
    case 15: rust ? rs_world_click_move(W.input, &W.pos, l) : cpp_world_click_move(W.input, &W.pos, l); return 0;
    case 16: rust ? rs_object_try_unlock_or_open(l) : cpp_object_try_unlock_or_open(l); return 0;
    case 17: rust ? rs_container_examine(l) : cpp_container_examine(l); return 0;
    case 18: rust ? rs_player_talk_to(c) : cpp_player_talk_to(c); return 0;
    case 19: return pv(rust ? rs_pick_test_character(&W.hit) : cpp_pick_test_character(&W.hit));
    case 20: rust ? rs_chain_attack_select(W.input) : cpp_chain_attack_select(W.input); return 0;
    case 21: rust ? rs_object_use_container() : cpp_object_use_container(); return 0;
    case 22: { int h = (a0 & 3) == 0 ? -1 : (int)(a0 % 1000); rust ? rs_hud_set_timed_highlight(h) : cpp_hud_set_timed_highlight(h); return 0; }
    }
    return 0;
}

static log_t log_c, log_r;
int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    unsigned long seed = argc > 2 ? strtoul(argv[2], NULL, 0) : 1;
    rng_state = seed;
    size_t gt = gtotal();
    unsigned char *before = (unsigned char *)malloc(gt), *after_c = (unsigned char *)malloc(gt), *after_r = (unsigned char *)malloc(gt);
    long calls[NF] = { 0 }, diffs[NF] = { 0 }, total = 0;
    for (long k = 0; k < cases; k++) {
        int f = (int)(k % NF);
        if (getenv("GT_TRACE"))
            fprintf(stderr, "case %ld %s\n", k, fnames[f]);
        case_seed = rnd();
        build_world();
        uint64_t a0 = rnd(), a1 = rnd();
        gsave(before);
        // The C++ statics of world_mouse_frame and the Rust's own run in step: both sides see every case.
        call_no = 0; log_c.n = 0; cur_log = &log_c;
        uint64_t rc = run(f, false, a0, a1);
        gsave(after_c);
        grestore(before);
        call_no = 0; log_r.n = 0; cur_log = &log_r;
        uint64_t rr = run(f, true, a0, a1);
        gsave(after_r);
        calls[f]++;
        size_t off = 0;
        int gd = gdiff(after_c, after_r, &off);
        bool logd = log_c.n != log_r.n || memcmp(log_c.v, log_r.v, sizeof(uint64_t) * log_c.n);
        if (rc != rr || gd >= 0 || logd) {
            diffs[f]++;
            total++;
            if (diffs[f] <= 3) {
                int at = 0;
                while (at < log_c.n && at < log_r.n && log_c.v[at] == log_r.v[at]) at++;
                printf("DIFF %s case %ld: result cpp %llx rs %llx; global %s +0x%zx; log %d/%d entries, first difference at %d (cpp %llx rs %llx)\n",
                       fnames[f], k, (unsigned long long)rc, (unsigned long long)rr, gd >= 0 ? gname(gd) : "-", off, log_c.n, log_r.n,
                       logd ? at : -1, at < log_c.n ? (unsigned long long)log_c.v[at] : 0ull,
                       at < log_r.n ? (unsigned long long)log_r.v[at] : 0ull);
            }
        }
    }
    printf("per function:\n");
    for (int f = 0; f < NF; f++)
        printf("  %-28s %ld calls %ld differences\n", fnames[f], calls[f], diffs[f]);
    printf("gametarget difftest: %ld cases, %ld differences\n", cases, total);
    return total ? 1 : 0;
}
