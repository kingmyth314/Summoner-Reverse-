// The trace test of tools/rust-game_misc-difftest.mjs (Rust port round 7, 2026-12-16; src/rust/notes/game_misc.md):
// every one of the module's 55 functions, C++ (cpp_*, the eight units under RUST_GAME_MISC) against Rust
// (rs_game_misc_*), on mocks of every game function they call, except the ray tests' geometry: the real ix unit
// (vsdk/unnamed_ix_0x53ac20.cpp) and vector unit (vsdk/unnamed_vector_0x523f30.cpp) are linked. Each mock logs its call
// with its arguments (floats in hex) and answers from a seeded generator, so both sides see the same world as long as
// they make the same calls. Per case: a random start state, one function on the C++, the state put back, the same
// function on the Rust with the same seed; the call logs, the results and the end states must be equal. A tenth of the
// cases instead call one of the 29 compared functions by its public name, through the glue's check wrapper (the test is
// compiled with RUST_GAME_MISC_CHECK): the mocks those functions reach answer deterministically, so the wrapper's two
// sides see the same world; its comparison totals are reported and must show no difference.
//
// The ray cases build random level objects in memory below 4 GB (a __ptr32 face pointer must round-trip): random
// vertices and faces (flags 0, 0x20, 0x200), random node trees (straddling nodes, single-face and face-list leaves,
// children always after their parent), a chain of 150 straddling nodes for the full stack, sphere radii on both sides
// of 0.0001, and a prior hit in *hit.
//
// Not compared: printf output ("resetting %s to attack %s"; both sides print to stdout).
// Not original code; no game files.
//
//   tracetest.exe CASES SEED
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdarg.h>
#include <string.h>
#include <math.h>
#include <string>
#include <vector>
#include <algorithm>
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"
#include "vsdk/os/console.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/os/frametime.h"
#include "vsdk/vfile/file.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "vsdk/math/ix.h"
#include "vsdk/geom/effect_mem.h"
#include "vsdk/ca/skeleton.h"
#include "vsdk/ca/character_instance.h"
#include "engine/s3d/s3d.h"
#include "engine/rendering/levelrender.h"
#include "engine/effects/effect_stream.h"
#include "engine/objects/objects.h"
#include "engine/objects/items.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/combat/combat.h"
#include "engine/ai/ai.h"
#include "engine/camera/camera.h"
#include "engine/gamesound/gamesound.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/script_internal.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/level_info.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "summoner/multi/multi.h"
#include "summoner/multi/unnamed_netpackets_0x441820.h"
#include "summoner/multi/unnamed_netsession_0x440b40.h"
#include "summoner/multi/unnamed_level_complete_0x4b0960.h"
#include "experimental/experimental.h"
#include "engine/rust/game_misc_rust.h"

struct hs_bytes { unsigned char b[0x38]; };
extern hs_bytes handle_slots[8];
extern char handle_slot_name_a[0x40], handle_slot_name_b[0x40], handle_slot_name_c[0x44];
extern int handle_slot_table[0x40], handle_slot_cd28, handle_slot_cd2c, handle_slot_cd74, handle_slot_cd78, handle_slot_current;
extern s3d_face *lobj_last_hit_face;
extern int lobj_last_hit_index;
extern "C" void rs_game_misc_check_function(int f, unsigned long long *checks, unsigned long long *diffs);

static bool ready;   // false during the static initialisers (the units' constructors call mocks)
static unsigned long long diff_lines;
void exp_log(const char *fmt, ...)
{
    if (++diff_lines > 20)
        return;
    va_list ap;
    va_start(ap, fmt);
    vprintf(fmt, ap);
    va_end(ap);
    printf("\n");
}

// ---- The world: a log and a seeded generator ------------------------------------------------------------------------

static std::string *trace;
static unsigned long long rng;
static unsigned rnd()
{
    rng ^= rng << 13;
    rng ^= rng >> 7;
    rng ^= rng << 17;
    return (unsigned)(rng >> 11);
}
static bool coin() { return rnd() & 1; }
static float rf(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() % 100001) / 100000.0f; }
static void logf(const char *fmt, ...)
{
    if (!ready)
        return;
    char buf[400];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(buf, sizeof buf, fmt, ap);
    va_end(ap);
    *trace += buf;
    *trace += '\n';
}
static const char *s(const char *p) { return p ? p : "(null)"; }
static unsigned hash(const char *p)
{
    unsigned h = 2166136261u;
    for (; p && *p; p++)
        h = (h ^ (unsigned char)*p) * 16777619u;
    return h;
}
static unsigned fb(float f) { unsigned u; memcpy(&u, &f, 4); return u; }

// Memory below 4 GB (the __ptr32 fields): the geometry, the action names.
static unsigned char *low;
static size_t low_used;
static void *low_alloc(size_t n)
{
    void *p = low + low_used;
    low_used += (n + 15) & ~(size_t)15;
    return p;
}

// The characters: four fake ones in raw storage (their constructors are not linked), and their instances.
alignas(16) static unsigned char char_store[4][sizeof(Character)];
alignas(16) static unsigned char inst_store[4][256];
alignas(16) static unsigned char info_store[4][sizeof(char_info)];
static Character *chars(int i) { return (Character *)char_store[i]; }
static int char_id(const void *p)
{
    for (int i = 0; i < 4; i++)
        if ((const unsigned char *)p >= char_store[i] && (const unsigned char *)p < char_store[i] + sizeof(Character))
            return i;
    if (p == &living_list)
        return 9;
    return p ? -2 : -1;
}
// The multiplayer players: three fake records.
static mp_player players[3];
static int player_id(const void *p) { for (int i = 0; i < 3; i++) if (p == &players[i]) return i; return p == &mp_player_list ? 9 : -1; }
// The items the mocks make.
static unsigned char item_store[8][64];
static item_info *fake_item(int i) { return (item_info *)item_store[i & 7]; }
static int item_id(const void *p) { for (int i = 0; i < 8; i++) if (p == item_store[i]) return i; return p ? -2 : -1; }
static Mempool *mock_pool;   // get / set_current_mempool
static unsigned char pools[4][16];
static int pool_id(const void *p) { for (int i = 0; i < 4; i++) if (p == pools[i]) return i; return p ? -2 : -1; }
// The containers' vtable (their constructor is not linked): slot 0 is deinit, which clang calls through the vtable.
static void logf(const char *fmt, ...);
static void fake_container_deinit(container *self)
{
    logf("container_deinit(v) %d", (int)(((unsigned char *)self - (unsigned char *)containers) / sizeof(container)));
}
static void (*fake_container_vtbl[2])(container *) = { fake_container_deinit, fake_container_deinit };

// ---- The mocks (every game function the units and the glue call, except ix and the vector unit) ----------------------

void exp_repro_tick() { logf("exp_repro_tick"); }
void exp_frame_begin() { logf("exp_frame_begin"); }
void exp_frame_end() { logf("exp_frame_end"); }
int exp_ws_mouse_tick(int *x, int *y, int *z) { logf("exp_ws_mouse_tick"); *x = (int)(rnd() % 640); *y = 5; *z = 0; return 0; }
void ClearFrameFlag5bd77c() { logf("clear_77c"); }
void ClearFrameFlag5bd504() { logf("clear_504"); }
void FrameDone() { logf("FrameDone"); reported_frametime = 0.0333f; }
void mouse_update() { logf("mouse_update"); }
void multi_do_frame() { logf("multi_do_frame"); }
void editor_dialogs_free_closed() { logf("editor_dialogs_free_closed"); }
void FrameEnd() { logf("FrameEnd"); }
// GameTimer: invalidate and valid deterministic, elapsed drawn.
void GameTimer::invalidate() { logf("timer_invalidate"); value = -1; }
bool GameTimer::valid() { return value != -1; }
bool GameTimer::elapsed() { bool v = rnd() % 3 == 0; logf("timer_elapsed %d -> %d", value, v); return v; }
// containers
void container::deinit() { logf("container_deinit %d", (int)(((unsigned char *)this - (unsigned char *)containers) / sizeof(container))); }
void obj::link_new(int type) { logf("link_new %d %d", (int)(((unsigned char *)this - (unsigned char *)containers) / sizeof(container)), type); }
float frand_range(float lo, float hi) { float v = rf(lo, hi); logf("frand_range %08x %08x -> %08x", fb(lo), fb(hi), fb(v)); return v; }
int item_type_find(const char *name) { int v = rnd() % 5 == 0 ? -1 : (int)(rnd() % 40); logf("item_type_find %s -> %d", name, v); return v; }
void matrix::set_from_axis_angle(const vector3 &axis, float angle)
{
    logf("set_from_axis_angle %08x %08x %08x %08x", fb(axis.x), fb(axis.y), fb(axis.z), fb(angle));
    rvec.x = angle;
}
// characters, items, cutscene scripts
void character_equip_item(item_info **old1, item_info **old2, Character *c, int slot, item_info *item)
{
    *old1 = rnd() % 3 == 0 ? fake_item(rnd()) : NULL;
    *old2 = rnd() % 3 == 0 ? fake_item(rnd()) : NULL;
    logf("equip char %d slot %d item %d -> %d %d", char_id(c), slot, item_id(item), item_id(*old1), item_id(*old2));
}
item_info *character_unequip_slot(Character *c, int slot, bool update)
{
    item_info *v = coin() ? fake_item(rnd()) : NULL;
    logf("unequip char %d slot %d %d -> %d", char_id(c), slot, update, item_id(v));
    return v;
}
void item_free(item_info *item) { logf("item_free %d", item_id(item)); }
void Character::deinit() { logf("char_deinit %d", char_id(this)); }
void ai_state::reset() { logf("ai_reset char %d", char_id((unsigned char *)this - offsetof(Character, ai))); }
void character_instance::clear_action_anims() { logf("clear_action_anims %d", (int)(((unsigned char *)this - inst_store[0]) / 256)); }
void script_entry_advance(script_object *so, Character *c)
{
    logf("advance %d char %d at %d", (int)(so - cutscene_script_objects), char_id(c), so->cur_action);
    so->cur_action++;
}
bool script_entry_check_done(script_object *so, Character *c)
{
    bool v = coin();
    logf("check_done %d char %d -> %d", (int)(so - cutscene_script_objects), char_id(c), v);
    return v;
}
void script_entry_jump_to_sequence(script_object *so, Character *c) { logf("jump_to_sequence %d char %d", (int)(so - cutscene_script_objects), char_id(c)); }
void StringPool::Reset() { logf("stringpool_reset %d", this == &cutscene_script_stringpool); }
void camera::set_target(Character *c) { logf("camera_set_target %d", char_id(c)); }
void camera::snap_to_target(bool a, bool b) { logf("camera_snap %d %d", a, b); }
Character *living_from_handle(int h) { Character *v = rnd() % 4 == 0 ? NULL : chars(rnd() % 4); logf("living_from_handle %d -> %d", h, char_id(v)); return v; }
// effect streamer
int effects_get_num_bases() { int v = (int)(rnd() % 4); logf("effects_get_num_bases -> %d", v); return v; }
void effect_base_read(unsigned int i, int *a, int *b, int *c, int *d) { logf("effect_base_read %u", i); *a = *b = *c = *d = 1; }
char *file_get_ext(const char *name)   // deterministic: from the last '.', or ""
{
    static char empty[1];
    const char *dot = name ? strrchr(name, '.') : NULL;
    return dot ? (char *)dot : empty;
}
bool effects_base_is_resident(const char *name) { return (hash(name) & 3) == 0; }
int File::open(const char *name, int mode, int path) { int v = rnd() % 4 == 0 ? -1 : 0; logf("file_open %s %d %d -> %d", s(name), mode, path, v); return v; }
int File::size(const char *name, int path) { int v = rnd() % 5 == 0 ? 0x50000 : (int)(rnd() % 0x3000); logf("file_size %d -> %d", path, v); return v; }
int File::seek(int pos, int origin) { logf("file_seek %d %d", pos, origin); return 0; }
int File::read(void *buf, int len, int min_ver, int unused)
{
    logf("file_read %s %d %d %d", buf == NULL ? "null" : buf == effect_stream_buffer ? "buffer" : "base", len, min_ver, unused);
    return len;
}
bool File::is_open() { bool v = coin(); logf("file_is_open -> %d", v); return v; }
int File::close() { logf("file_close"); return 0; }
int File::get_async_status() { int v = (int)(rnd() % 3) - 1; logf("file_async_status -> %d", v); return v; }
int effects_find_base(const char *name) { int v = rnd() % 4 == 0 ? -1 : (int)(rnd() % 30); logf("effects_find_base %s -> %d", name, v); return v; }
static char stream_base_buf[16];
char *effect_base_alloc_stream_buffer(int i) { char *v = rnd() % 4 == 0 ? NULL : stream_base_buf; logf("alloc_stream_buffer %d -> %d", i, v != NULL); return v; }
void effect_base_finish_stream(int i) { logf("finish_stream %d pool %d", i, pool_id(mock_pool)); }
Mempool *get_current_mempool() { return mock_pool; }
void set_current_mempool(Mempool *p) { logf("set_current_mempool %d", pool_id(p)); mock_pool = p; }
void FileReader::attach_memory(void *buf, int size) { logf("attach_memory %d %d", buf == effect_stream_buffer, size); }
bool skeleton::read(FileReader *r, const char *name, int path) { logf("skeleton_read %d pool %d", path, pool_id(mock_pool)); return true; }
static unsigned char vim_store[8];
vim *vim_load_file(FileReader *r, int bm) { vim *v = coin() ? (vim *)vim_store : NULL; logf("vim_load_file %d -> %d", bm, v != NULL); return v; }
// level scripts
int music_find_by_name(const char *name) { int v = (int)(hash(name) % 9); logf("music_find_by_name %s -> %d", name, v); return v; }
int savegame::get_flag(int level, const char *name) { int v = rnd() % 3 == 0; logf("get_flag %d %s -> %d", level, name, v); return v; }
void script_npc_set_disabled(const char *name, bool d) { logf("npc_set_disabled %s %d", name, d); }
void script_npc_goto_label(const char *name, int label) { logf("npc_goto_label %s %d", name, label); }
void game_stage_set(int stage) { logf("game_stage_set %d", stage); }
void party_set_level(int level) { logf("party_set_level %d", level); }
Character *party_member_join(const char *name, int level, bool leader, bool place, int idx)
{
    Character *v = chars(rnd() % 4);
    logf("party_member_join %s %d %d %d %d -> %d", name, level, leader, place, idx, char_id(v));
    return v;
}
item_info *item_create_by_name(const char *name) { item_info *v = fake_item(hash(name)); logf("item_create_by_name %s -> %d", name, item_id(v)); return v; }
void party_inventory_add_item(item_info *item, int a, int b) { logf("inventory_add %d %d %d", item_id(item), a, b); }
// multiplayer
void mp_broadcast_packet(ubyte *data, int size, bool skip)
{
    std::string h;
    char b[4];
    for (int i = 0; i < size; i++) { snprintf(b, sizeof b, "%02x", data[i]); h += b; }
    logf("mp_broadcast_packet %d %d %s", size, skip, h.c_str());
}
void mp_broadcast_packet_buffered(ubyte *data, int size, bool skip)
{
    std::string h;
    char b[4];
    for (int i = 0; i < size; i++) { snprintf(b, sizeof b, "%02x", data[i]); h += b; }
    logf("mp_broadcast_packet_buffered %d %d %s", size, skip, h.c_str());
}
void multi_send_packet_buffered(ubyte *data, int size, mp_player *to, bool flush)
{
    std::string h;
    char b[4];
    for (int i = 0; i < size; i++) { snprintf(b, sizeof b, "%02x", data[i]); h += b; }
    logf("multi_send_packet_buffered %d %d %s", size, flush, h.c_str());
}
obj *mp_obj_from_net_handle(int h) { Character *v = rnd() % 5 == 0 ? NULL : chars(rnd() % 4); logf("mp_obj_from_net_handle %d -> %d", h, char_id(v)); return v; }
static int ai_char(void *ai) { return char_id((unsigned char *)ai - offsetof(Character, ai)); }
void ai_state::net_attack_target(Character *t) { logf("net_attack_target %d %d", ai_char(this), char_id(t)); }
void ai_state::attack_target_sub10(Character *t) { logf("attack_target_sub10 %d %d", ai_char(this), char_id(t)); }
void ai_state::attack_target(Character *t) { logf("attack_target %d %d", ai_char(this), char_id(t)); }
bool ai_state::is_mode(int mode, int sub) { bool v = coin(); logf("is_mode %d %d %d -> %d", ai_char(this), mode, sub, v); return v; }
void ai_state::go_idle() { logf("go_idle %d", ai_char(this)); }
void living_combat::apply_net_exchange(int hit, int move, int defence, int skill, bool special)
{
    logf("apply_net_exchange %d %d %d %d %d %d", char_id((unsigned char *)this - offsetof(Character, combat)), hit, move, defence, skill, special);
}
void mp_forward_cur_packet_buffered(void *from) { logf("mp_forward %p", from); }

// ---- The state compared after each call --------------------------------------------------------------------------------

struct region { void *p; size_t n; };
static std::vector<region> regions;
static void add_region(void *p, size_t n) { regions.push_back({ p, n }); }
static void state_get(std::vector<unsigned char> &out)
{
    out.clear();
    for (auto &r : regions)
        out.insert(out.end(), (unsigned char *)r.p, (unsigned char *)r.p + r.n);
}
static void state_set(const std::vector<unsigned char> &in)
{
    size_t o = 0;
    for (auto &r : regions) {
        memcpy(r.p, in.data() + o, r.n);
        o += r.n;
    }
}

// ---- The arguments of one case -------------------------------------------------------------------------------------

static struct {
    int i, handle, level;
    float f;
    bool clear, special;
    unsigned char hit, variant, skill;
    const char *name;
    Mempool *pool;
    void *target;
    vector3 pos;
    lobj_ray *ray;
    lobj_hit *hit_rec;
    s3d_face *face;
    s3d_geometry *g;
    s3d_geom_block *block;
    void *root;
    ubyte *data;
    move_info *move;
    dialogue_action *action;
    ubyte rgb[3];
} A;
static void state_handler_enter() { logf("state_enter %d", gameseq_state_cur); if (rnd() % 4 == 0) cpp_gameseq_set_state(4); }
static void state_handler_frame() { logf("state_frame %d", gameseq_state_cur); }
static void state_handler_leave() { logf("state_leave %d", gameseq_state_cur); }

typedef long long (*callf)();
#define LL(x) ((long long)(x))
struct row {
    const char *name;
    callf cpp, rs, pub;   // pub: the public name (NULL when the function is trace-only)
};
// (the rows are written out below; a macro per signature kept them short)
#define RV(label, cpp, rs) { label, []() -> long long { cpp; return 0; }, []() -> long long { rs; return 0; }, NULL }
#define RVP(label, cpp, rs, pub) { label, []() -> long long { cpp; return 0; }, []() -> long long { rs; return 0; }, []() -> long long { pub; return 0; } }
#define RR(label, cpp, rs) { label, []() -> long long { return LL(cpp); }, []() -> long long { return LL(rs); }, NULL }
#define RRP(label, cpp, rs, pub) { label, []() -> long long { return LL(cpp); }, []() -> long long { return LL(rs); }, []() -> long long { return LL(pub); } }

static const row rows[RS_GM_FUNCTIONS] = {
    RVP("gameseq_init", cpp_gameseq_init(), rs_game_misc_gameseq_init(), gameseq_init()),
    RVP("gameseq_set_state", cpp_gameseq_set_state(A.i), rs_game_misc_gameseq_set_state(A.i), gameseq_set_state(A.i)),
    RRP("gameseq_get_state", cpp_gameseq_get_state(), rs_game_misc_gameseq_get_state(), gameseq_get_state()),
    RRP("gameseq_get_prev_state", cpp_gameseq_get_prev_state(), rs_game_misc_gameseq_get_prev_state(), gameseq_get_prev_state()),
    RRP("gameseq_get_next_state", cpp_gameseq_get_next_state(), rs_game_misc_gameseq_get_next_state(), gameseq_get_next_state()),
    RR("GameTick", cpp_GameTick(), rs_game_misc_game_tick()),
    RVP("GameStateSwap", cpp_GameStateSwap(), rs_game_misc_game_state_swap(), GameStateSwap()),
    RV("mp_send_level_complete", cpp_mp_send_level_complete(A.level), rs_game_misc_mp_send_level_complete(A.level)),
    RV("mp_handle_level_complete", cpp_mp_handle_level_complete(A.data, NULL), rs_game_misc_mp_handle_level_complete(A.data, NULL)),
    RV("mp_mark_level_complete", cpp_mp_mark_level_complete(A.level), rs_game_misc_mp_mark_level_complete(A.level)),
    RV("mp_send_difficulty_complete", cpp_mp_send_difficulty_complete(A.level), rs_game_misc_mp_send_difficulty_complete(A.level)),
    RV("mp_handle_difficulty_complete", cpp_mp_handle_difficulty_complete(A.data, NULL), rs_game_misc_mp_handle_difficulty_complete(A.data, NULL)),
    RV("mp_mark_difficulty_complete", cpp_mp_mark_difficulty_complete(A.level), rs_game_misc_mp_mark_difficulty_complete(A.level)),
    RV("mp_send_living_combat", cpp_mp_send_living_combat(A.i, A.handle, A.variant, A.move, A.hit, A.skill, A.special),
       rs_game_misc_mp_send_living_combat(A.i, A.handle, A.variant, A.move, A.hit, A.skill, A.special)),
    RV("mp_handle_combat_sequence", cpp_mp_handle_combat_sequence(A.data, (void *)0x1234), rs_game_misc_mp_handle_combat_sequence(A.data, (void *)0x1234)),
    RVP("iceland01_init", cpp_ls_rand_iceland01_init(), rs_game_misc_rand_iceland01_init(), ls_rand_iceland01_init()),
    RVP("grasslandnite01_init", cpp_ls_rand_grasslandnite01_init(), rs_game_misc_rand_grasslandnite01_init(), ls_rand_grasslandnite01_init()),
    RVP("desertnite01_init", cpp_ls_rand_desertnite01_init(), rs_game_misc_rand_desertnite01_init(), ls_rand_desertnite01_init()),
    RV("orenianite01_init", cpp_ls_rand_orenianite01_init(), rs_game_misc_rand_orenianite01_init()),
    RV("orenia01_init", cpp_ls_rand_orenia01_init(), rs_game_misc_rand_orenia01_init()),
    RV("grassland01_init", cpp_ls_rand_grassland01_init(), rs_game_misc_rand_grassland01_init()),
    RV("grassland01_action", cpp_ls_rand_grassland01_action(A.action), rs_game_misc_rand_grassland01_action(A.action)),
    RVP("hillsnite01_init", cpp_ls_rand_hillsnite01_init(), rs_game_misc_rand_hillsnite01_init(), ls_rand_hillsnite01_init()),
    RVP("containers_reset", cpp_containers_reset(), rs_game_misc_containers_reset(), containers_reset()),
    RV("containers_free_all", cpp_containers_free_all(), rs_game_misc_containers_free_all()),
    RR("container_obj_create", cpp_container_obj_create(&A.pos, A.f), rs_game_misc_container_obj_create(&A.pos, A.f)),
    RVP("obj_mark_for_delete", cpp_obj_mark_for_delete(&containers[A.i]), rs_game_misc_obj_mark_for_delete(&containers[A.i]),
        obj_mark_for_delete(&containers[A.i])),
    RVP("handle_slot_release", cpp_handle_slot_release(A.handle), rs_game_misc_handle_slot_release(A.handle), handle_slot_release(A.handle)),
    RV("handle_slots_reset_thunk", cpp_handle_slots_reset_thunk(), rs_game_misc_handle_slots_reset_thunk()),
    RV("handle_slots_reset", cpp_handle_slots_reset(), rs_game_misc_handle_slots_reset()),
    RV("cutscene_script_unload", cpp_cutscene_script_unload(), rs_game_misc_cutscene_script_unload()),
    RV("cutscene_script_entries_frame", cpp_cutscene_script_entries_frame(), rs_game_misc_cutscene_script_entries_frame()),
    RRP("cutscene_script_table", cpp_cutscene_script_table(), rs_game_misc_cutscene_script_table(), cutscene_script_table()),
    RRP("cutscene_script_is_active", cpp_cutscene_script_is_active(), rs_game_misc_cutscene_script_is_active(), cutscene_script_is_active()),
    RV("effects_read_all_bases", cpp_effects_read_all_bases(), rs_game_misc_effects_read_all_bases()),
    RV("effect_stream_init", cpp_effect_stream_init(), rs_game_misc_effect_stream_init()),
    RRP("effect_stream_queue_add", cpp_effect_stream_queue_add(A.name, A.pool, A.target), rs_game_misc_effect_stream_queue_add(A.name, A.pool, A.target),
        effect_stream_queue_add(A.name, A.pool, A.target)),
    RRP("effect_stream_queue_contains", cpp_effect_stream_queue_contains(A.name), rs_game_misc_effect_stream_queue_contains(A.name),
        effect_stream_queue_contains(A.name)),
    RR("effect_stream_start", cpp_effect_stream_start(), rs_game_misc_effect_stream_start()),
    RRP("effect_stream_next", cpp_effect_stream_next(), rs_game_misc_effect_stream_next(), effect_stream_next()),
    RRP("file_type_from_ext", cpp_file_type_from_ext(A.name), rs_game_misc_file_type_from_ext(A.name), file_type_from_ext(A.name)),
    RR("effect_stream_open_current", cpp_effect_stream_open_current(), rs_game_misc_effect_stream_open_current()),
    RVP("effect_stream_push_mempool", cpp_effect_stream_push_mempool(A.pool), rs_game_misc_effect_stream_push_mempool(A.pool),
        effect_stream_push_mempool(A.pool)),
    RVP("effect_stream_pop_mempool", cpp_effect_stream_pop_mempool(), rs_game_misc_effect_stream_pop_mempool(), effect_stream_pop_mempool()),
    RR("effect_stream_update", cpp_effect_stream_update(), rs_game_misc_effect_stream_update()),
    RR("effect_stream_finish_entry", cpp_effect_stream_finish_entry(), rs_game_misc_effect_stream_finish_entry()),
    RVP("effect_stream_reset", cpp_effect_stream_reset(), rs_game_misc_effect_stream_reset(), effect_stream_reset()),
    RV("effect_stream_flush", cpp_effect_stream_flush(), rs_game_misc_effect_stream_flush()),
    RVP("lobj_raycast", cpp_lobj_raycast(A.i, A.ray, A.hit_rec, A.clear), rs_game_misc_lobj_raycast(A.i, A.ray, A.hit_rec, A.clear),
        lobj_raycast(A.i, A.ray, A.hit_rec, A.clear)),
    RVP("lobj_ray_test_geometry", cpp_lobj_ray_test_geometry(A.face, A.g, A.i, A.ray, A.hit_rec),
        rs_game_misc_lobj_ray_test_geometry(A.face, A.g, A.i, A.ray, A.hit_rec), lobj_ray_test_geometry(A.face, A.g, A.i, A.ray, A.hit_rec)),
    RVP("lobj_ray_test_faces", cpp_lobj_ray_test_faces(A.face, A.g, A.i, A.ray, A.hit_rec),
        rs_game_misc_lobj_ray_test_faces(A.face, A.g, A.i, A.ray, A.hit_rec), lobj_ray_test_faces(A.face, A.g, A.i, A.ray, A.hit_rec)),
    RVP("lobj_sphere_test_faces", cpp_lobj_sphere_test_faces(A.face, A.g, A.i, A.ray, A.hit_rec),
        rs_game_misc_lobj_sphere_test_faces(A.face, A.g, A.i, A.ray, A.hit_rec), lobj_sphere_test_faces(A.face, A.g, A.i, A.ray, A.hit_rec)),
    RVP("lobj_raycast_bsp", cpp_lobj_raycast_bsp(A.block, A.root, A.g, A.i, A.ray, A.hit_rec),
        rs_game_misc_lobj_raycast_bsp(A.block, A.root, A.g, A.i, A.ray, A.hit_rec), lobj_raycast_bsp(A.block, A.root, A.g, A.i, A.ray, A.hit_rec)),
    RVP("lobj_raycast_all", cpp_lobj_raycast_all(A.ray, A.hit_rec), rs_game_misc_lobj_raycast_all(A.ray, A.hit_rec), lobj_raycast_all(A.ray, A.hit_rec)),
    RVP("lighting_sample_stub", cpp_lighting_sample_stub(1, 2, NULL, &A.rgb[0], &A.rgb[1], &A.rgb[2]),
        rs_game_misc_lighting_sample_stub(1, 2, NULL, &A.rgb[0], &A.rgb[1], &A.rgb[2]),
        lighting_sample_stub(1, 2, NULL, &A.rgb[0], &A.rgb[1], &A.rgb[2])),
};

// ---- The random level objects ------------------------------------------------------------------------------------------

struct bsp_node { unsigned plane; float d; unsigned link; };
static lobj *the_lobjs;
static lobj_ray *the_ray;
static lobj_hit *the_hit;
static const int MAXV = 12, MAXF = 10, MAXN = 160, MAXL = 64;

static void random_matrix(matrix *m)
{
    float h = rf(-3.2f, 3.2f), p = coin() ? 0.0f : rf(-0.5f, 0.5f);
    float ch = cosf(h), sh = sinf(h), cp = cosf(p), sp = sinf(p);
    m->rvec.x = ch; m->rvec.y = 0; m->rvec.z = -sh;
    m->uvec.x = sh * sp; m->uvec.y = cp; m->uvec.z = ch * sp;
    m->fvec.x = sh * cp; m->fvec.y = -sp; m->fvec.z = ch * cp;
}

// One geometry in low memory: vertices, faces, a node tree (random, or a chain of straddling nodes), the face lists.
static s3d_geometry *random_geometry(bool chain)
{
    s3d_geometry *g = (s3d_geometry *)low_alloc(sizeof(s3d_geometry));
    memset(g, 0, sizeof *g);
    int nv = 3 + (int)(rnd() % (MAXV - 2)), nf = 1 + (int)(rnd() % MAXF);
    g->vertices = (vector3 *)low_alloc(sizeof(vector3) * nv);
    for (int i = 0; i < nv; i++)
        g->vertices[i] = vector3(rf(-4, 4), rf(-4, 4), rf(-4, 4));
    g->faces = (s3d_face *)low_alloc(sizeof(s3d_face) * nf);
    static const ushort face_flags[] = { 0, 0x20, 0x200, 0x220 };
    for (int i = 0; i < nf; i++) {
        s3d_face *f = &g->faces[i];
        f->flags = face_flags[rnd() % 4];
        for (int k = 0; k < 3; k++)
            f->v[k] = (ushort)(rnd() % nv);
        vector3 a = g->vertices[f->v[1]] - g->vertices[f->v[0]], b = g->vertices[f->v[2]] - g->vertices[f->v[0]];
        vector3 n = a.cross(b);
        float l = sqrtf(n.x * n.x + n.y * n.y + n.z * n.z);
        f->normal = l > 1e-6f ? vector3(n.x / l, n.y / l, n.z / l) : vector3(0, 1, 0);
    }
    g->num_vertices = nv;
    g->num_faces = nf;
    // the face lists: {count, faces...}
    ushort *lists = (ushort *)low_alloc(sizeof(ushort) * MAXL);
    int nl = 0;
    int list_at[8], nlists = 0;
    while (nlists < 8 && nl + 5 < MAXL) {
        int cnt = (int)(rnd() % 4);
        list_at[nlists++] = nl;
        lists[nl++] = (ushort)cnt;
        for (int k = 0; k < cnt; k++)
            lists[nl++] = (ushort)(rnd() % nf);
    }
    int nn = chain ? 150 : 1 + (int)(rnd() % 16);
    bsp_node *nodes = (bsp_node *)low_alloc(sizeof(bsp_node) * nn);
    for (int i = 0; i < nn; i++) {
        bsp_node *n = &nodes[i];
        unsigned leaf = coin() ? (0x80000000u | ((unsigned)list_at[rnd() % nlists] << 16)) : ((rnd() % nf) << 16);
        if (chain) {
            n->plane = (rnd() & 0x3fffffff) | (i + 1 < nn ? 0x80000000u : 0);
            n->d = 0.0f;
            n->link = leaf | (i + 1 < nn ? (unsigned)(i + 1) : 0);
            continue;
        }
        unsigned bits = rnd() & 0x3fffffff;
        unsigned first = 0;
        int rest = nn - 1 - i;   // children after i
        if (rest >= 1 && coin()) {
            first = (unsigned)(i + 1 + rnd() % rest);
            bool both = first + 1 < (unsigned)nn && coin();
            if (both)
                bits |= 0xc0000000u;
            else
                bits |= coin() ? 0x80000000u : 0x40000000u;
        }
        n->plane = bits;
        n->d = coin() ? rf(-0.05f, 0.05f) : rf(-4, 4);
        n->link = leaf | first;
    }
    g->block._unk00 = lists;
    g->block._unk04 = nodes;
    g->block._unk08 = rnd() % 8 ? 1 : 0;
    return g;
}

static void random_ray(lobj_ray *ray, bool chain)
{
    memset(ray, 0, sizeof *ray);
    if (chain) {
        ray->start = the_lobjs[0].pos;
        ray->dir = vector3(0.01f, 0.0f, 0.0f);
    } else {
        ray->start = vector3(rf(-6, 6), rf(-6, 6), rf(-6, 6));
        ray->dir = vector3(rf(-12, 12), rf(-12, 12), rf(-12, 12));
    }
    static const float radii[] = { 0.0f, 0.00005f, 0.0001f, 0.5f, 2.0f };
    ray->_unk18 = radii[rnd() % 5];
    ray->flags = (int)(rnd() & 7);
    ray->require_flags = rnd() % 3 == 0 ? (rnd() & 3) : 0;
    ray->exclude_flags = rnd() % 3 == 0 ? (rnd() & 0xc) : 0;
    ray->stop_t = rf(0, 1.2f);
    ray->local_start = vector3(rf(-4, 4), rf(-4, 4), rf(-4, 4));
    ray->local_dir = vector3(rf(-8, 8), rf(-8, 8), rf(-8, 8));
}

// ---- main ----------------------------------------------------------------------------------------------------------------

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    unsigned long long seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    bool verbose = getenv("GM_VERBOSE") != NULL;
    trace = new std::string;
    ready = true;
    for (unsigned long long base = 0x10000000ull; base < 0x7f000000ull && !low; base += 0x1000000ull)
        low = (unsigned char *)VirtualAlloc((void *)base, 64u << 20, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    if (!low) {
        printf("no memory below 4 GB\n");
        return 2;
    }
    the_lobjs = (lobj *)low_alloc(sizeof(lobj) * 3);
    the_ray = (lobj_ray *)low_alloc(sizeof(lobj_ray));
    the_hit = (lobj_hit *)low_alloc(sizeof(lobj_hit));
    size_t low_mark = low_used;

    // The state the functions can write.
    add_region(&gameseq_state_cur, 4); add_region(&gameseq_state_prev, 4); add_region(&gameseq_state_next, 4);
    add_region(&gameseq_state_pending, 1);
    add_region(handle_slots, sizeof handle_slots); add_region(handle_slot_name_a, 0x40); add_region(handle_slot_name_b, 0x40);
    add_region(handle_slot_name_c, 0x44); add_region(handle_slot_table, sizeof handle_slot_table);
    add_region(&handle_slot_cd28, 4); add_region(&handle_slot_cd2c, 4); add_region(&handle_slot_cd74, 4);
    add_region(&handle_slot_cd78, 4); add_region(&handle_slot_current, 4);
    add_region(containers, sizeof containers);
    add_region(cutscene_script_objects, sizeof cutscene_script_objects);
    add_region(&cutscene_script_object_count, 4); add_region(&cutscene_navpoint_count, 4); add_region(&cutscene_time, 4);
    add_region(cutscene_script_name, sizeof cutscene_script_name);
    add_region(cutscene_saved_equipment, sizeof cutscene_saved_equipment); add_region(&cutscene_saved_equipment_count, 4);
    add_region(&effect_stream_base, 4); add_region(&effect_stream_saved_mempool, 8);
    add_region(effect_stream_queue, sizeof effect_stream_queue); add_region(&effect_stream_state, 4);
    add_region(&effect_stream_queue_count, 4); add_region(&effect_stream_cur, 4);
    add_region(&lobj_last_hit_face, 8); add_region(&lobj_last_hit_index, 4);
    add_region(&level_music, 4); add_region(&game_flags, 4); add_region(&reported_frametime, 4);
    add_region(&game_mouse_x, 4);
    add_region(char_store, sizeof char_store); add_region(players, sizeof players); add_region(&mock_pool, 8);
    add_region(mp_packet_table, sizeof(mp_packet_info) * MP_NUM_PACKET_TYPES);
    add_region(the_ray, sizeof(lobj_ray)); add_region(the_hit, sizeof(lobj_hit)); add_region(A.rgb, 3);
    add_region(vim_store, sizeof vim_store);

    static const char *const level_names[] = { "rand-iceland01", "rand-orenianite01_v3", "RAND-ORENIA01_V3", "rand-orenia01",
                                               "rand-grassland01_v3", "Rand-Grassland01", "rand-grassland01_v2" };
    static const char *const file_names[] = { "fire.rfx", "ICE.RFX", "skel.mvf", "mesh.vim", "pic.peg", "noext", "a.b.rfx",
                                              "x.Vim", "", "boom.rfx", "smoke.rfx" };
    static const char *const action_names[] = { "KorelHostile", "zanehostile", "ZaneHostile", "Other", "" };
    unsigned long long diffs = 0, by_fn[RS_GM_FUNCTIONS] = { 0 }, cases_fn[RS_GM_FUNCTIONS] = { 0 }, calls = 0, pub_cases = 0;
    std::vector<unsigned char> s0, s_cpp, s_rs;
    for (long n = 0; n < cases; n++) {
        rng = 0x9e3779b97f4a7c15ull * (seed * 1000003 + n) + 1;
        rnd();
        low_used = low_mark;
        // ---- a random start state
        gameseq_state_cur = (int)(rnd() % 15);
        gameseq_state_prev = (int)(rnd() % 15);
        gameseq_state_next = (int)(rnd() % 15);
        gameseq_state_pending = rnd() % 3 == 0;
        for (int i = 0; i < 15; i++) {
            gameseq_state_table[i].enter = rnd() % 4 ? state_handler_enter : NULL;
            gameseq_state_table[i].frame = rnd() % 4 ? state_handler_frame : NULL;
            gameseq_state_table[i].leave = rnd() % 4 ? state_handler_leave : NULL;
        }
        game_frozen = rnd() % 4 == 0;
        reported_frametime = 0.01f * (float)(rnd() % 7);
        game_flags = (coin() ? GF_MULTIPLAYER : 0) | (coin() ? GF_CUTSCENE : 0);
        for (int i = 0; i < MP_NUM_PACKET_TYPES; i++)
            mp_packet_table[i].sent = rnd() % 4 == 0 ? (int)(rnd() % 3) : 0;
        effect_stream_state = (int)(rnd() % 4);
        effect_stream_queue_count = (int)(rnd() % 6);
        if (rnd() % 20 == 0)
            effect_stream_queue_count = 100;
        effect_stream_cur = (int)(rnd() % 7) - 1;
        effect_stream_base = (int)(rnd() % 5) - 1;
        effect_stream_saved_mempool = (Mempool *)pools[rnd() % 4];
        mock_pool = (Mempool *)pools[rnd() % 4];
        for (int i = 0; i < 6; i++) {
            memset(&effect_stream_queue[i], 0, sizeof effect_stream_queue[i]);
            strcpy(effect_stream_queue[i].name, file_names[rnd() % 11]);
            effect_stream_queue[i].target = coin() ? (void *)vim_store : NULL;
            effect_stream_queue[i].pool = (Mempool *)pools[rnd() % 4];
        }
        for (int i = 0; i < 8; i++) {
            memset(&handle_slots[i], 0, sizeof handle_slots[i]);
            int h = rnd() % 3 ? (int)(rnd() % 6) - 1 : -1;
            memcpy(handle_slots[i].b + 0x30, &h, 4);
            int a = coin();
            memcpy(handle_slots[i].b + 0x2c, &a, 4);
        }
        strcpy(handle_slot_name_a, "a"); strcpy(handle_slot_name_b, "bb"); strcpy(handle_slot_name_c, "ccc");
        for (int i = 0; i < 0x40; i++) handle_slot_table[i] = (int)rnd();
        handle_slot_cd28 = handle_slot_cd2c = handle_slot_cd74 = handle_slot_cd78 = 7;
        handle_slot_current = (int)(rnd() % 8);
        for (int i = 0; i < MAX_CONTAINERS; i++) {
            *(void **)&containers[i] = (void *)fake_container_vtbl;
            containers[i].type = rnd() % 3 == 0 ? OBJ_TYPE_CONTAINER : OBJ_TYPE_NONE;
            containers[i].num_items = (int)(rnd() % 4);
            containers[i].lock = (float)(rnd() % 3);
            containers[i].obj_flags = rnd() & 0xff;
        }
        if (rnd() % 10 == 0)
            for (int i = 0; i < MAX_CONTAINERS; i++)
                containers[i].type = OBJ_TYPE_CONTAINER;
        // characters
        memset(char_store, 0, sizeof char_store);
        living_list.live_next = chars(0);
        for (int i = 0; i < 4; i++) {
            Character *c = chars(i);
            c->live_next = i + 1 < 4 ? chars(i + 1) : &living_list;
            c->type = rnd() % 3 == 0 ? 7 : rnd() % 3 == 0 ? 9 : 4;
            c->flags = rnd() & 0x1fff;
            c->cutscene_object = rnd() % 3 == 0 ? -1 : (int)(rnd() % 4);
            c->instance = (character_instance *)inst_store[i];
            c->info = (char_info *)info_store[i];
            c->info->species = (int)(rnd() % 2);
            c->handle = (int)(rnd() % 6);
            c->ai.target = (int)(rnd() % 6);
            snprintf(c->name, sizeof c->name, "char%d", i);
            static navpoint navs[4];
            navs[i].type = (int)(rnd() % 3);
            c->start_navpoint = rnd() % 3 == 0 ? NULL : &navs[i];
        }
        cur_character = chars(rnd() % 4);
        // cutscene scripts
        cutscene_script_object_count = (int)(rnd() % 5);
        for (int i = 0; i < 5; i++) {
            script_object *so = &cutscene_script_objects[i];
            so->end_mode = rnd() % 4 == 0 ? -1 : 0;
            so->suspended = rnd() % 5 == 0;
            so->handle = (int)(rnd() % 6);
            so->timer.value = rnd() % 3 == 0 ? -1 : (int)(rnd() % 100);
            so->num_actions = (int)(rnd() % 5);
            so->cur_action = (int)(rnd() % 6) - 1;
            for (int k = 0; k < 6; k++)
                so->actions[k].type = coin() ? (int)(SCRIPT_ACTION_SYNCH + rnd() % 2) : (int)(rnd() % 30);
        }
        cutscene_navpoint_count = (int)(rnd() % 9);
        cutscene_time = 0.5f * (float)(rnd() % 9);
        strcpy(cutscene_script_name, coin() ? "" : "cut_cscript.tbl");
        cutscene_saved_equipment_count = (int)(rnd() % 4);
        for (int i = 0; i < 4; i++) {
            cutscene_saved_equipment[i].c = chars(rnd() % 4);
            cutscene_saved_equipment[i].item = coin() ? fake_item(rnd()) : NULL;
            cutscene_saved_equipment[i].slot = (int)(rnd() % 10);
        }
        the_cutscene.sequence_started = coin();
        // levels and multiplayer
        level_music = (int)(rnd() % 9);
        cur_level_index = (int)(rnd() % 40);
        strcpy(level_script_name, level_names[rnd() % 7]);
        US_open_demo = coin();
        mp_player_list.next = &players[0];
        for (int i = 0; i < 3; i++) {
            players[i].next = i + 1 < 3 ? &players[i + 1] : &mp_player_list;
            players[i].profile_flags = rnd();
            players[i].flags = rnd() & 1;
        }
        mp_local_player = rnd() % 4 == 0 ? NULL : &players[rnd() % 3];
        // the arguments
        A.i = (int)(rnd() % 40);
        A.handle = (int)(rnd() % 7) - 1;
        A.level = (int)(rnd() % 30) - 2;
        A.f = rf(0, 3);
        A.clear = coin();
        A.special = coin();
        A.hit = (unsigned char)(rnd() % 2);
        A.variant = (unsigned char)rnd();
        A.skill = (unsigned char)(rnd() % 3 == 0 ? SKILL_BACKSTAB : rnd() % 40);
        A.name = rnd() % 15 == 0 ? NULL : file_names[rnd() % 11];
        A.pool = (Mempool *)pools[rnd() % 4];
        A.target = coin() ? (void *)vim_store : NULL;
        A.pos = vector3(rf(-9, 9), rf(-9, 9), rf(-9, 9));
        static ubyte packet[16];
        for (int i = 0; i < 16; i++) packet[i] = (ubyte)rnd();
        packet[0] = (ubyte)(rnd() % 2);
        A.data = packet;
        static unsigned char move_store[sizeof(move_info)];
        memset(move_store, 0, sizeof move_store);
        ((move_info *)move_store)->category = (int)(rnd() % 300) - 20;
        A.move = coin() ? (move_info *)move_store : NULL;
        dialogue_action *act = (dialogue_action *)low_alloc(sizeof(dialogue_action));
        memset(act, 0, sizeof *act);
        char *an = (char *)low_alloc(16);
        strcpy(an, action_names[rnd() % 5]);
        act->name = an;
        A.action = act;
        A.rgb[0] = A.rgb[1] = A.rgb[2] = (ubyte)rnd();
        // the level objects
        bool chain = rnd() % 12 == 0;
        int nl = 1 + (int)(rnd() % 3);
        for (int i = 0; i < nl; i++) {
            lobj *l = &the_lobjs[i];
            memset(l, 0, sizeof *l);
            l->mesh = random_geometry(chain);
            l->flags = rnd() & 0xf;
            l->pos = vector3(rf(-3, 3), rf(-3, 3), rf(-3, 3));
            if (chain)
                l->orient = matrix(vector3(1, 0, 0), vector3(0, 1, 0), vector3(0, 0, 1));
            else
                random_matrix(&l->orient);
        }
        lobjs = the_lobjs;
        num_lobjs = nl;
        random_ray(the_ray, chain);
        s3d_geometry *g0 = the_lobjs[0].mesh;
        the_ray->face = &g0->faces[rnd() % g0->num_faces];
        memset(the_hit, 0, sizeof *the_hit);
        if (coin()) {
            the_hit->num_hits = 1 + (int)(rnd() % 3);
            the_hit->t = rf(0, 1.2f);
        }
        A.ray = the_ray;
        A.hit_rec = the_hit;
        A.g = g0;
        A.face = &g0->faces[rnd() % g0->num_faces];
        if (!chain && rnd() % 4) {
            // Aim the ray at a point of a face (so that the hit paths run): from one side of its plane through it, in the
            // object's frame (local_start / local_dir, for the face and tree tests called directly) and in the world
            // (start / dir, for lobj_raycast and _all, whose transform gives about the same local ray).
            s3d_face *f = coin() ? A.face : &g0->faces[rnd() % g0->num_faces];
            vector3 *v0 = &g0->vertices[f->v[0]], *v1 = &g0->vertices[f->v[1]], *v2 = &g0->vertices[f->v[2]];
            float u = rf(0, 1), v = rf(0, 1);
            if (u + v > 1.0f) { u = 1.0f - u; v = 1.0f - v; }
            vector3 p = *v0 + (*v1 - *v0) * u + (*v2 - *v0) * v;
            vector3 n = f->normal * (coin() ? 1.0f : -1.0f);
            if (rnd() % 3 == 0)
                n = vector3(rf(-1, 1), rf(-1, 1), rf(-1, 1));
            the_ray->local_start = p + n * rf(0.2f, 3.0f);
            the_ray->local_dir = (p - the_ray->local_start) * rf(1.05f, 2.5f);
            lobj *l0 = &the_lobjs[0];
            the_ray->start = l0->pos + the_ray->local_start.unrotated(l0->orient);
            the_ray->dir = the_ray->local_dir.unrotated(l0->orient);
            the_ray->face = f;
            if (coin()) {
                the_ray->require_flags = 0;
                the_ray->exclude_flags = 0;
            }
            if (coin())
                A.face = f;
        }
        A.block = &g0->block;
        A.root = g0->block._unk04;
        if (A.i >= nl)
            A.i = (int)(rnd() % nl);
        repro_rand_state rs0 = { (unsigned)rnd(), 0, 0 };
        repro_rand_set(&rs0);

        // ---- the function
        bool pub = rnd() % 10 == 0;
        int f = (int)(rnd() % RS_GM_FUNCTIONS);
        if (chain)
            f = 48 + (int)(rnd() % 2) * 4;   // lobj_raycast or lobj_raycast_bsp on the chain
        if (pub && !rows[f].pub)
            pub = false;
        if ((f == 8 || f == 11) && rnd() % 4)   // the L_CMPLT / D_CMPLT handlers: mostly a level or difficulty in range
            memcpy(A.data, &A.level, 4);
        if (f == 37 && !A.name)   // queue_contains: the C runtime's _stricmp faults on NULL on both sides (no caller passes it)
            A.name = file_names[0];
        if (verbose) {
            fprintf(stderr, "case %ld: %s%s\n", n, pub ? "wrapper " : "", rows[f].name);
            fflush(stderr);
        }
        unsigned long long world_seed = rng;
        state_get(s0);
        if (pub) {   // the check wrapper alone: it compares inside; it must find no difference
            trace->clear();
            rows[f].pub();
            pub_cases++;
            state_set(s0);
            continue;
        }
        trace->clear();
        rng = world_seed;
        long long r_cpp = rows[f].cpp();
        std::string t_cpp = *trace;
        state_get(s_cpp);
        state_set(s0);
        trace->clear();
        rng = world_seed;
        long long r_rs = rows[f].rs();
        std::string t_rs = *trace;
        state_get(s_rs);
        cases_fn[f]++;
        calls += std::count(t_cpp.begin(), t_cpp.end(), '\n');
        bool same_state = s_cpp == s_rs, same_r = r_cpp == r_rs;
        if (t_cpp != t_rs || !same_state || !same_r) {
            diffs++;
            by_fn[f]++;
            if (diffs <= 5) {
                printf("case %ld (%s) differs:%s%s%s\n", n, rows[f].name, t_cpp != t_rs ? " calls" : "", same_state ? "" : " state",
                       same_r ? "" : " result");
                if (!same_state) {
                    size_t o = 0, k = 0;
                    while (o < s_cpp.size() && s_cpp[o] == s_rs[o]) o++;
                    for (size_t acc = 0; k < regions.size(); k++) { if (o < acc + regions[k].n) { printf("  state region %zu +0x%zx\n", k, o - acc); break; } acc += regions[k].n; }
                }
                size_t a = 0, b = 0;
                while (a < t_cpp.size() || b < t_rs.size()) {   // the first differing call
                    size_t ea = t_cpp.find('\n', a), eb = t_rs.find('\n', b);
                    std::string la = a < t_cpp.size() ? t_cpp.substr(a, ea - a) : "(end)";
                    std::string lb = b < t_rs.size() ? t_rs.substr(b, eb - b) : "(end)";
                    if (la != lb) {
                        printf("  C++:  %s\n  Rust: %s\n", la.c_str(), lb.c_str());
                        break;
                    }
                    a = ea == std::string::npos ? t_cpp.size() : ea + 1;
                    b = eb == std::string::npos ? t_rs.size() : eb + 1;
                }
            }
        }
        state_set(s_cpp);
    }
    unsigned long long checks = 0, cdiffs = 0;
    for (int i = 0; i < RS_GM_FUNCTIONS; i++) {
        unsigned long long c, d;
        rs_game_misc_check_function(i, &c, &d);
        checks += c;
        cdiffs += d;
    }
    printf("game_misc trace test (%ld cases, seed %llu): %llu differences; %llu world calls logged (C++ side); %llu cases "
           "through the check wrapper; comparisons in the wrapper: %llu (%llu differences)\n",
           cases, seed, diffs, calls, pub_cases, checks, cdiffs);
    for (int i = 0; i < RS_GM_FUNCTIONS; i++) {
        unsigned long long c, d;
        rs_game_misc_check_function(i, &c, &d);
        printf("  %-30s %6llu cases %6llu differences", rows[i].name, cases_fn[i], by_fn[i]);
        if (c)
            printf("   (wrapper: %llu compared, %llu differences)", c, d);
        printf("\n");
    }
    return diffs || cdiffs ? 1 : 0;
}
