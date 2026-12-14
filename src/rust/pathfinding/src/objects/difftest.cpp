// The differential test of the Rust port's objects module (2026-12-14, round 3: src/rust/notes/objects.md;
// tools/rust-objects-difftest.mjs builds and runs it). Not original code, no game files.
//
// One instance of the data, as in the game's check build (objects-design.md): the Rust library compiled alone
// (objects/difftest_root.rs) owns obj_slots, the lists, the counters and item_obj_pool; the unit, compiled with
// RUST_OBJECTS, gives the C++ reference bodies (cpp_<name>) and the C++ that stays (constructors, the three virtual
// deinit, Character::process_anim); the glue (modern/rust_objects.cpp, its public names renamed away) gives the
// shims and constructs the pool. This file's public names call the C++ bodies.
//
// Each case: objects_init, a random population (objects from an arena created through obj_create / link_new,
// fragmented by deinit, handle counters near the wrap, the item pool partly or fully used, containers with gold and
// other items, fake characters on both living lists, players holding handles, speech and cooldown records, level
// objects with door flags and pick layers), then one ported function with random arguments, first the C++ body,
// then (from the same saved state) the Rust export. Compared: the result, every byte of the Rust-owned data, the
// object arena, obj_active_list, both living list heads, the player list, the speech and cooldown tables, and the
// ordered log of every call into other C++ (the mocks below log their arguments, floats by bits).
// Output on stderr (container::deinit prints to stdout). Exit code 0 when nothing differs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <new>
#include "engine/rust/objects_rust.h"
#include "engine/ai/ai.h"
#include "engine/s3d/s3d.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/math/vector.h"
#include "vsdk/gr/gr.h"
#include "summoner/summoner.h"
#include "summoner/multi/multi.h"

// ---- data the unit reads that no linked file defines --------------------------------------------------------------
ItemType item_types[MAX_ITEM_TYPES];

// ---- a small generator (xorshift) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static float rnd_f(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / 16777216.0f; }

// ---- the call log ----
static char call_log[1 << 16];
static size_t log_len;
static bool log_full;
static void logf(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int n = vsnprintf(call_log + log_len, sizeof call_log - log_len, fmt, ap);
    va_end(ap);
    if (n > 0 && log_len + n < sizeof call_log)
        log_len += n;
    else
        log_full = true;
}
static unsigned fb(float f) { unsigned u; memcpy(&u, &f, 4); return u; }

// ---- the fake world ----
enum { NOBJ = 48, NCONT = 8, NCHAR = 10, NPLAYER = 4, NLOBJ = 6, NITEM = 24, NMESH = 4 };
struct alignas(16) obj_block { unsigned char b[sizeof(obj)]; };
struct alignas(16) cont_block { unsigned char b[sizeof(container)]; };
struct alignas(16) char_block { unsigned char b[sizeof(Character)]; };
struct alignas(16) player_block { unsigned char b[sizeof(Player)]; };
struct alignas(16) inst_block { unsigned char b[sizeof(character_instance)]; };
struct world {
    obj_block objs[NOBJ];
    cont_block conts[NCONT];
    char_block chars[NCHAR];
    inst_block insts[NCHAR];
    player_block players[NPLAYER];
    lobj lobjs_[NLOBJ];
    item_info items[NITEM];
    vim meshes[NMESH];
    int pick_layers[NLOBJ];
    int next_cont;              // container_obj_create's next block
    int ray_calls;
};
static world W;
static obj *wobj(int i) { return (obj *)W.objs[i].b; }
static container *wcont(int i) { return (container *)W.conts[i].b; }
static Character *wch(int i) { return (Character *)W.chars[i].b; }
static Player *wpl(int i) { return (Player *)W.players[i].b; }
static long idx_of(const void *p)
{
    const unsigned char *q = (const unsigned char *)p;
    if (!p) return -1;
    if (q >= (const unsigned char *)W.objs && q < (const unsigned char *)(W.objs + NOBJ)) return 1000 + (q - (const unsigned char *)W.objs) / sizeof(obj_block);
    if (q >= (const unsigned char *)W.conts && q < (const unsigned char *)(W.conts + NCONT)) return 2000 + (q - (const unsigned char *)W.conts) / sizeof(cont_block);
    if (q >= (const unsigned char *)W.chars && q < (const unsigned char *)(W.chars + NCHAR)) return 3000 + (q - (const unsigned char *)W.chars) / sizeof(char_block);
    if (q >= (const unsigned char *)item_obj_pool && q < (const unsigned char *)item_obj_pool + 1001 * sizeof(item_obj)) return 4000 + (q - (const unsigned char *)item_obj_pool) / sizeof(item_obj);
    if (q >= (const unsigned char *)W.lobjs_ && q < (const unsigned char *)(W.lobjs_ + NLOBJ)) return 6000 + (q - (const unsigned char *)W.lobjs_) / sizeof(lobj);
    if (q >= (const unsigned char *)W.items && q < (const unsigned char *)(W.items + NITEM)) return 7000 + (q - (const unsigned char *)W.items) / sizeof(item_info);
    return -2;
}

// ---- the mocks: every game function the unit and the shims call ----
void Character::update_footsteps() { logf("footsteps(%ld) ", idx_of(this)); }
void Character::move_frame() { logf("move_frame(%ld) ", idx_of(this)); }
void character_instance::process(float frametime, bool, int lod) { logf("process(%ld %08x %d) ", (long)((inst_block *)this - W.insts), fb(frametime), lod); }
void items_init_pool() { logf("items_init_pool "); }
void living_entity_reset_tables() { logf("reset_tables "); }
void cast_effect_tracks_reset() { logf("cast_tracks_reset "); }
void ai_do_frame() { logf("ai_do_frame "); }
void item_free(item_info *it) { logf("item_free(%ld) ", idx_of(it)); }
bool GameTimer::elapsed() { logf("elapsed(%d) ", value); return value % 3 == 0; }
void door_update(lobj *l) { logf("door_update(%ld) ", idx_of(l)); }
int lobj::pick_layer(const vector3 *pos, int r)
{
    int i = (int)(this - W.lobjs_);
    logf("pick_layer(%d %08x %08x %08x %d) ", i, fb(pos->x), fb(pos->y), fb(pos->z), r);
    return W.pick_layers[i];
}
static void log_ray(const lobj_ray *r)
{
    logf("ray(%08x %08x %08x %08x %08x %08x %08x %d %u %u %08x) ", fb(r->start.x), fb(r->start.y), fb(r->start.z), fb(r->dir.x),
         fb(r->dir.y), fb(r->dir.z), fb(r->_unk18), r->flags, r->require_flags, r->exclude_flags, fb(r->min_radius));
}
static void fake_hit(lobj_hit *h, uint32_t seed)
{
    uint32_t s = seed * 2654435761u + (uint32_t)W.ray_calls++ * 40503u;
    h->num_hits = (s >> 3) % 3;
    float t = (float)((s >> 8) & 0xffff) / 65536.0f;
    if ((s & 7) == 0) t = -t;
    h->t = t;
    h->face = (int)((s >> 24) % 50) - 1;
}
void lobj_raycast(int i, lobj_ray *ray, lobj_hit *hit, bool clear)
{
    logf("raycast(%d %d) ", i, (int)clear);
    log_ray(ray);
    fake_hit(hit, (uint32_t)i + fb(ray->start.y));
}
void lobj_raycast_all(lobj_ray *ray, lobj_hit *hit)
{
    logf("raycast_all ");
    log_ray(ray);
    fake_hit(hit, 77 + fb(ray->start.x));
}
void vector3::unrotate(const matrix &m)
{
    logf("unrotate(%08x %08x %08x) ", fb(x), fb(y), fb(z));
    float a = x * m.rvec.x + y * m.uvec.x, b = y * m.uvec.y - z, c = z * m.fvec.z + x;
    x = a; y = b; z = c;
}
bool gr_cull_sphere(const vector3 *pos, float radius, bool ignore_far)
{
    logf("cull(%08x %08x %08x %08x %d) ", fb(pos->x), fb(pos->y), fb(pos->z), fb(radius), (int)ignore_far);
    return ((fb(pos->x) ^ fb(pos->y) ^ fb(radius)) >> 7) & 1;
}
container *container_obj_create(const vector3 *pos, float lock)
{
    logf("container_obj_create(%08x %08x %08x %08x) ", fb(pos->x), fb(pos->y), fb(pos->z), fb(lock));
    if (W.next_cont >= NCONT)
        return NULL;
    container *c = new (W.conts[W.next_cont++].b) container();
    c->pos = *pos;
    c->lock = lock;
    return c;
}
// objects_free_all deletes without unlinking; the original relies on an empty list. Here the arena's delete also
// unlinks, so the loop ends and both sides can be compared (the same on both).
void operator delete(void *p) noexcept
{
    long i = idx_of(p);
    if (i == -1)
        return;
    if (i >= 1000 && i < 5000) {
        obj *o = (obj *)p;
        logf("delete(%ld) ", i);
        if (o->next && o->prev) {
            o->prev->next = o->next;
            o->next->prev = o->prev;
        }
        o->next = o->prev = NULL;
        return;
    }
    free(p);
}
void operator delete(void *p, size_t) noexcept { operator delete(p); }

// ---- the public names: the C++ bodies (the reference) ----
static obj_ob_cpp *cpp_ob(obj *o) { return static_cast<obj_ob_cpp *>(o); }
static item_obj_ob_cpp *cpp_io(item_obj *o) { return static_cast<item_obj_ob_cpp *>(o); }
static container_ob_cpp *cpp_ct(container *o) { return static_cast<container_ob_cpp *>(o); }
void living_entities_update_footsteps() { cpp_living_entities_update_footsteps(); }
void objects_init() { cpp_objects_init(); }
void obj::link_new(int type) { cpp_ob(this)->cpp_link_new(type); }
int obj_create(obj *o) { return cpp_obj_create(o); }
int obj_handle_base_next() { return cpp_obj_handle_base_next(); }
void objects_free_all_thunk() { cpp_objects_free_all_thunk(); }
void objects_free_all() { cpp_objects_free_all(); }
bool obj::is_living() { return cpp_ob(this)->cpp_is_living(); }
bool obj::is_dead_type() { return cpp_ob(this)->cpp_is_dead_type(); }
item_obj *item_obj_spawn(item_info *i, const vector3 *p, const matrix *o, int c, int l, int y) { return cpp_item_obj_spawn(i, p, o, c, l, y); }
container *level_item_spawn(item_info *i, const vector3 *p, const matrix *o, int c, int l, int y) { return cpp_level_item_spawn(i, p, o, c, l, y); }
int item_obj::is_gold() { return cpp_io(this)->cpp_is_gold(); }
bool item_obj::is_in_view() { return cpp_io(this)->cpp_is_in_view(); }
bool container::is_in_view() { return cpp_ct(this)->cpp_is_in_view(); }
void container::add_item(item_obj *it) { cpp_ct(this)->cpp_add_item(it); }
void container::remove_item(item_obj *it) { cpp_ct(this)->cpp_remove_item(it); }
void container::clear() { cpp_ct(this)->cpp_clear(); }
item_obj *container::get_item(int i) { return cpp_ct(this)->cpp_get_item(i); }
obj *obj_from_handle(int h) { return cpp_obj_from_handle(h); }
Character *living_from_handle(int h) { return cpp_living_from_handle(h); }
int handle_to_index(int h) { return cpp_handle_to_index(h); }
void objects_reset() { cpp_objects_reset(); }
void living_entity_level_start() { cpp_living_entity_level_start(); }
void objects_do_frame() { cpp_objects_do_frame(); }
void objects_delete_marked() { cpp_objects_delete_marked(); }
void living_entities_move_all() { cpp_living_entities_move_all(); }
void objects_update_frame() { cpp_objects_update_frame(); }

// ---- the state compared ----
struct region { const char *name; void *p; size_t n; };
static region regions[] = {
    { "obj_slots", (void *)obj_slots, sizeof(obj_slot) * MAX_OBJECTS },
    { "obj_used_list", (void *)&obj_used_list, sizeof(obj_used_list) },
    { "obj_free_list", (void *)&obj_free_list, sizeof(obj_free_list) },
    { "num_objects", (void *)&num_objects, sizeof(int) },
    { "obj_handle_next", (void *)&obj_handle_next, sizeof(int) },
    { "obj_handle_max", (void *)&obj_handle_max, sizeof(int) },
    { "obj_slots_unk_9438a8", (void *)&obj_slots_unk_9438a8, sizeof(int) },
    { "objects_initialized", (void *)&objects_initialized, sizeof(bool) },
    { "item_obj_pool", (void *)item_obj_pool, sizeof(item_obj) * 1001 },
    { "obj_active_list", (void *)&obj_active_list, sizeof(obj) },
    { "living_list", (void *)&living_list, sizeof(Character) },
    { "living_list_inactive", (void *)&living_list_inactive, sizeof(Character) },
    { "player_list_other", (void *)&player_list_other, sizeof(Player) },
    { "character_speech", (void *)character_speech, sizeof(character_speech_record) * MAX_CHARACTER_SPEECH },
    { "spell_cooldowns", (void *)spell_cooldowns, sizeof(spell_cooldown) * MAX_SPELL_COOLDOWNS },
    { "world", (void *)&W, sizeof(W) },
    { "level_s3d", (void *)&level_s3d, sizeof(level_s3d) },
    { "game_flags", (void *)&game_flags, sizeof(int) },
};
enum { NREG = sizeof(regions) / sizeof(regions[0]) };
static size_t state_size()
{
    size_t n = 0;
    for (int i = 0; i < NREG; i++) n += regions[i].n;
    return n;
}
static void save(unsigned char *b) { for (int i = 0; i < NREG; i++) { memcpy(b, regions[i].p, regions[i].n); b += regions[i].n; } }
static void load(const unsigned char *b) { for (int i = 0; i < NREG; i++) { memcpy(regions[i].p, b, regions[i].n); b += regions[i].n; } }
// The first differing region and offset, or NULL.
static const char *diff_state(const unsigned char *a, const unsigned char *b, size_t *off)
{
    for (int i = 0; i < NREG; i++) {
        if (memcmp(a, b, regions[i].n)) {
            size_t o = 0;
            while (a[o] == b[o]) o++;
            *off = o;
            return regions[i].name;
        }
        a += regions[i].n;
        b += regions[i].n;
    }
    return NULL;
}

// ---- the world generator ----
static mp_player fake_mp;
static void link_living(Character *head, Character *c)
{
    c->live_prev = head->live_prev;
    c->live_next = head;
    head->live_prev->live_next = c;
    head->live_prev = c;
}
static item_info *rnd_item()
{
    if (rnd_in(8) == 0) return NULL;
    return &W.items[rnd_in(NITEM)];
}
static void rnd_matrix(matrix *m)
{
    float *f = (float *)m;
    for (int i = 0; i < 9; i++) f[i] = rnd_f(-1.0f, 1.0f);
}
static void make_world()
{
    memset(&W, 0, sizeof W);
    W.next_cont = 0;
    // item types: names (gold in two spellings), meshes
    static const char *names[] = { "gold", "GOLD", "Gold ", "Short Sword", "golden" };
    for (int i = 0; i < 8; i++) {
        item_types[i].name = names[rnd_in(5)];
        item_types[i].mesh = &W.meshes[rnd_in(NMESH)];
    }
    for (int i = 0; i < NMESH; i++) {
        W.meshes[i].center = vector3(rnd_f(-2, 2), rnd_f(-2, 2), rnd_f(-2, 2));
        W.meshes[i].radius = rnd_f(0, 3);
    }
    for (int i = 0; i < NITEM; i++) {
        W.items[i].type = rnd_in(10) ? &item_types[rnd_in(8)] : NULL;
        W.items[i].charges = rnd_in(5);
    }
    // the item pool: types and fields of every record (vtables stay)
    int used = rnd_in(4) == 0 ? 1000 : rnd_in(4) == 0 ? rnd_in(1000) : rnd_in(20);
    for (int i = 0; i <= 1000; i++) {
        item_obj *io = &item_obj_pool[i];
        io->type = i < used ? (rnd_in(10) ? 3 : 0) : 0;
        if (i < used && rnd_in(30) == 0) io->type = 0;  // holes
        io->next = io->prev = NULL;
        io->item = rnd_item();
        io->count = rnd_in(100);
        io->in_container = NULL;
        io->pos = vector3(rnd_f(-50, 50), rnd_f(-5, 5), rnd_f(-50, 50));
        rnd_matrix(&io->orient);
        io->ground_face = -1;
        io->obj_flags = rnd_in(8);
    }
    // the C++ list heads and globals
    cpp_objects_init();
    game_flags = rnd_in(4) == 0 ? 2 : rnd_in(2);
    fake_mp.flags = rnd_in(2);
    mp_local_player = rnd_in(3) ? &fake_mp : NULL;
    obj_handle_next = rnd_in(4) == 0 ? obj_handle_max - rnd_in(4) : 1 + rnd_in(1000);
    reported_frametime = rnd_f(0.0f, 0.2f);
    // objects in the arena, linked and given handles (as link_new does), some deinit-ed again
    int nobj = rnd_in(NOBJ);
    for (int i = 0; i < NOBJ; i++) {
        obj *o = new (W.objs[i].b) obj();
        o->type = rnd_in(12);
        o->pos = vector3(rnd_f(-50, 50), rnd_f(-5, 5), rnd_f(-50, 50));
        if (i < nobj) {
            cpp_ob(o)->cpp_link_new(o->type);
            o->obj_flags = rnd_in(8);
            if (rnd_in(6) == 0) o->deinit();
            if (o->type == 1 || o->type == 2) o->type = rnd_in(2) ? 0 : 2;   // type 1 objects must be characters
        }
    }
    // pool items in the active list
    for (int i = 0; i < used && i < 40; i++)
        if (item_obj_pool[i].type == 3 && rnd_in(2)) {
            cpp_ob(&item_obj_pool[i])->cpp_link_new(3);
            item_obj_pool[i].obj_flags = rnd_in(8);
        }
    // containers
    for (int i = 0; i < NCONT / 2; i++) {
        container *c = new (W.conts[i].b) container();
        W.next_cont = i + 1;
        c->mesh_item_type = rnd_in(3) == 0 ? -1 : rnd_in(8);
        c->pos = vector3(rnd_f(-50, 50), rnd_f(-5, 5), rnd_f(-50, 50));
        rnd_matrix(&c->orient);
        int n = rnd_in(8);
        for (int k = 0; k < n; k++) {
            int j = rnd_in(40);
            item_obj *io = &item_obj_pool[j];
            if (io->in_container) continue;
            c->items[c->num_items++] = io;
            io->in_container = c;
        }
        if (rnd_in(10) == 0) {
            // out of range (clear zeroes all 16); its items unhooked first, or a remove_item would shift the
            // fields after items[] into the array and the next clear dereference them (the C++'s own behaviour
            // on such a container, not a case the game makes)
            for (int k = 0; k < c->num_items; k++)
                c->items[k]->in_container = NULL;
            c->num_items = rnd_in(2) ? -rnd_in(3) : 17 + rnd_in(2);
        }
        if (rnd_in(2)) {
            cpp_ob(c)->cpp_link_new(11);
            c->obj_flags = rnd_in(8);
        }
    }
    // characters on the two living lists, some type 1 in the active list
    for (int i = 0; i < NCHAR; i++) {
        Character *c = wch(i);
        // obj's vtable (a deinit of a character runs obj::deinit here; Character's own is not linked)
        memcpy((void *)c, (void *)wobj(0), sizeof(void *));
        c->instance = (character_instance *)W.insts[i].b;
        c->type = rnd_in(3) ? 7 : 1;
        int which = rnd_in(3);
        if (which == 0) link_living(&living_list, c);
        else if (which == 1) link_living(&living_list_inactive, c);
        if (c->type == 1 && rnd_in(2)) {
            cpp_ob(c)->cpp_link_new(1);
            c->obj_flags = rnd_in(8);
        }
    }
    // players holding handles
    player_list_other.next = player_list_other.prev = &player_list_other;
    for (int i = 0; i < NPLAYER; i++) {
        if (!rnd_in(2)) continue;
        Player *p = wpl(i);
        p->prev = player_list_other.prev;
        p->next = &player_list_other;
        player_list_other.prev->next = p;
        player_list_other.prev = p;
        int k = rnd_in(NOBJ);
        p->handle = rnd_in(3) ? wobj(k)->handle : rnd_in(3) ? -1 : (int)rnd();
    }
    // speech, cooldowns
    for (int i = 0; i < MAX_CHARACTER_SPEECH; i++) {
        character_speech[i].speaker = rnd_in(2) ? -1 : rnd_in(5000);
        character_speech[i].time_left = rnd_f(-0.1f, 0.4f);
    }
    for (int i = 0; i < MAX_SPELL_COOLDOWNS; i++) {
        spell_cooldowns[i].handle = rnd_in(3) ? -1 : rnd_in(5000);
        spell_cooldowns[i].timer.value = rnd_in(100);
    }
    // level objects
    level_s3d.num_meshes = rnd_in(NLOBJ + 1);
    level_s3d.meshes = W.lobjs_;
    for (int i = 0; i < NLOBJ; i++) {
        W.lobjs_[i].flags = rnd_in(2) ? 0x100 : rnd_in(0x400);
        W.pick_layers[i] = rnd_in(3);
    }
    if (rnd_in(20) == 0) objects_initialized = false;
    // the handle counter again (the population above moved it), near the wrap in one case of four
    obj_handle_next = rnd_in(4) == 0 ? obj_handle_max - rnd_in(3) : 1 + rnd_in(1000);
}
static int rnd_handle()
{
    switch (rnd_in(6)) {
    case 0: return -1;
    case 1: return (int)rnd();
    case 2: return -rnd_in(3000);
    case 3: return rnd_in(1000);
    default: {
        obj *o = rnd_in(3) ? wobj(rnd_in(NOBJ)) : (obj *)&item_obj_pool[rnd_in(40)];
        return o->handle + (rnd_in(8) == 0 ? 1000 : 0);
    }
    }
}
static obj *rnd_obj()
{
    switch (rnd_in(4)) {
    case 0: return (obj *)&item_obj_pool[rnd_in(40)];
    case 1: return wcont(rnd_in(NCONT / 2));
    case 2: return wch(rnd_in(NCHAR));
    default: return wobj(rnd_in(NOBJ));
    }
}

// ---- one function on both sides ----
enum {
    F_FOOTSTEPS, F_INIT, F_LINK_NEW, F_CREATE, F_BASE_NEXT, F_FREE_ALL_THUNK, F_FREE_ALL, F_IS_LIVING, F_IS_DEAD,
    F_SPAWN, F_LEVEL_SPAWN, F_IS_GOLD, F_IO_VIEW, F_CT_VIEW, F_ADD, F_REMOVE, F_CLEAR, F_GET, F_FROM_HANDLE,
    F_LIVING_FROM, F_TO_INDEX, F_RESET, F_LEVEL_START, F_DO_FRAME, F_DELETE_MARKED, F_MOVE_ALL, F_UPDATE_FRAME, F_N
};
static const char *const fname[F_N] = {
    "living_entities_update_footsteps", "objects_init", "obj_link_new", "obj_create", "obj_handle_base_next",
    "objects_free_all_thunk", "objects_free_all", "obj_is_living", "obj_is_dead_type", "item_obj_spawn",
    "level_item_spawn", "obj_is_gold", "item_obj_is_in_view", "container_is_in_view", "container_add_item",
    "container_remove_item", "container_clear", "container_get_item", "obj_from_handle", "living_from_handle",
    "handle_to_index", "objects_reset", "living_entity_level_start", "objects_do_frame", "objects_delete_marked",
    "living_entities_move_all", "objects_update_frame",
};
struct args {
    int h, i, type, count, level_item, layer;
    obj *o;
    container *c;
    item_obj *it;
    item_info *item;
    vector3 pos;
    matrix m;
};
static long long run(int f, const args &a, bool rust)
{
    switch (f) {
    case F_FOOTSTEPS: rust ? rs_living_entities_update_footsteps() : cpp_living_entities_update_footsteps(); return 0;
    case F_INIT: rust ? rs_objects_init() : cpp_objects_init(); return 0;
    case F_LINK_NEW: rust ? rs_obj_link_new(a.o, a.type) : cpp_ob(a.o)->cpp_link_new(a.type); return 0;
    case F_CREATE: return rust ? rs_obj_create(a.o) : cpp_obj_create(a.o);
    case F_BASE_NEXT: return rust ? rs_obj_handle_base_next() : cpp_obj_handle_base_next();
    case F_FREE_ALL_THUNK: rust ? rs_objects_free_all_thunk() : cpp_objects_free_all_thunk(); return 0;
    case F_FREE_ALL: rust ? rs_objects_free_all() : cpp_objects_free_all(); return 0;
    case F_IS_LIVING: return rust ? rs_obj_is_living(a.o) : cpp_ob(a.o)->cpp_is_living();
    case F_IS_DEAD: return rust ? rs_obj_is_dead_type(a.o) : cpp_ob(a.o)->cpp_is_dead_type();
    case F_SPAWN: return idx_of(rust ? rs_item_obj_spawn(a.item, &a.pos, &a.m, a.count, a.level_item, a.layer)
                                     : cpp_item_obj_spawn(a.item, &a.pos, &a.m, a.count, a.level_item, a.layer));
    case F_LEVEL_SPAWN: return idx_of(rust ? rs_level_item_spawn(a.item, &a.pos, &a.m, a.count, a.level_item, a.layer)
                                           : cpp_level_item_spawn(a.item, &a.pos, &a.m, a.count, a.level_item, a.layer));
    case F_IS_GOLD: return rust ? rs_item_obj_is_gold(a.it) : cpp_io(a.it)->cpp_is_gold();
    case F_IO_VIEW: return rust ? rs_item_obj_is_in_view(a.it) : cpp_io(a.it)->cpp_is_in_view();
    case F_CT_VIEW: return rust ? rs_container_is_in_view(a.c) : cpp_ct(a.c)->cpp_is_in_view();
    case F_ADD: rust ? rs_container_add_item(a.c, a.it) : cpp_ct(a.c)->cpp_add_item(a.it); return 0;
    case F_REMOVE: rust ? rs_container_remove_item(a.c, a.it) : cpp_ct(a.c)->cpp_remove_item(a.it); return 0;
    case F_CLEAR: rust ? rs_container_clear(a.c) : cpp_ct(a.c)->cpp_clear(); return 0;
    case F_GET: return idx_of(rust ? rs_container_get_item(a.c, a.i) : cpp_ct(a.c)->cpp_get_item(a.i));
    case F_FROM_HANDLE: return idx_of(rust ? rs_obj_from_handle(a.h) : cpp_obj_from_handle(a.h));
    case F_LIVING_FROM: return idx_of(rust ? rs_living_from_handle(a.h) : cpp_living_from_handle(a.h));
    case F_TO_INDEX: return rust ? rs_handle_to_index(a.h) : cpp_handle_to_index(a.h);
    case F_RESET: rust ? rs_objects_reset() : cpp_objects_reset(); return 0;
    case F_LEVEL_START: rust ? rs_living_entity_level_start() : cpp_living_entity_level_start(); return 0;
    case F_DO_FRAME: rust ? rs_objects_do_frame() : cpp_objects_do_frame(); return 0;
    case F_DELETE_MARKED: rust ? rs_objects_delete_marked() : cpp_objects_delete_marked(); return 0;
    case F_MOVE_ALL: rust ? rs_living_entities_move_all() : cpp_living_entities_move_all(); return 0;
    case F_UPDATE_FRAME: rust ? rs_objects_update_frame() : cpp_objects_update_frame(); return 0;
    }
    return 0;
}
static void make_args(int f, args *a)
{
    memset(a, 0, sizeof *a);
    a->h = rnd_handle();
    a->o = rnd_obj();
    a->type = rnd_in(12);
    a->c = wcont(rnd_in(NCONT / 2));
    a->it = &item_obj_pool[rnd_in(40)];
    a->i = rnd_in(20) - 2;
    a->item = rnd_item();
    a->pos = vector3(rnd_f(-50, 50), rnd_f(-5, 5), rnd_f(-50, 50));
    rnd_matrix(&a->m);
    a->count = rnd_in(200);
    a->level_item = rnd_in(50) - 1;
    a->layer = rnd_in(4) - 1;
    if (f == F_CREATE && rnd_in(10) == 0) a->o = NULL;
    if ((f == F_LINK_NEW || f == F_CREATE) && a->o == (obj *)wch(0)) a->o = wobj(rnd_in(NOBJ));
    if (f == F_LINK_NEW || f == F_CREATE) {   // a fresh object (not in the list): an arena block not linked
        for (int k = 0; k < NOBJ; k++)
            if (!wobj(k)->next) { a->o = wobj(k); break; }
    }
    if ((f == F_IO_VIEW) && (!a->it->item || !a->it->item->type)) a->it->item = &W.items[0], W.items[0].type = &item_types[0];
    if (f == F_FREE_ALL || f == F_FREE_ALL_THUNK || f == F_RESET) {
        // the original needs an empty active list (objects deinit-ed first) except for what its delete unlinks
        if (rnd_in(2)) { obj_active_list.next = obj_active_list.prev = &obj_active_list; }
    }
}

int main(int argc, char **argv)
{
    int cases = argc > 1 ? atoi(argv[1]) : 100000;
    rng_state = 0x9e3779b97f4a7c15ull ^ (uint64_t)(argc > 2 ? atoll(argv[2]) : 1);
    size_t n = state_size();
    unsigned char *s0 = (unsigned char *)malloc(n), *s1 = (unsigned char *)malloc(n), *s2 = (unsigned char *)malloc(n);
    static char log1[sizeof call_log];
    long long calls[F_N] = {}, diffs[F_N] = {}, total = 0;
    int shown = 0;
    for (int c = 0; c < cases; c++) {
        int f = c % F_N;
        if (getenv("DT_TRACE")) fprintf(stderr, "case %d %s\n", c, fname[f]);
        make_world();
        args a;
        make_args(f, &a);
        save(s0);
        log_len = 0; log_full = false; call_log[0] = 0;
        long long r1 = run(f, a, false);
        size_t l1 = log_len;
        memcpy(log1, call_log, l1);
        save(s1);
        load(s0);
        log_len = 0; call_log[0] = 0;
        long long r2 = run(f, a, true);
        save(s2);
        calls[f]++;
        size_t off = 0;
        const char *where = diff_state(s1, s2, &off);
        bool d = r1 != r2 || where || l1 != log_len || memcmp(log1, call_log, l1) || log_full;
        if (d) {
            diffs[f]++;
            total++;
            if (shown++ < 10) {
                fprintf(stderr, "case %d %s: result cpp %lld rs %lld", c, fname[f], r1, r2);
                if (where) fprintf(stderr, "; state %s +0x%zx", where, off);
                if (l1 != log_len || memcmp(log1, call_log, l1)) fprintf(stderr, "\n  log cpp: %.*s\n  log rs:  %.*s", (int)(l1 > 600 ? 600 : l1), log1, (int)(log_len > 600 ? 600 : log_len), call_log);
                fprintf(stderr, "\n");
            }
        }
    }
    fprintf(stderr, "objects difftest: %d cases\n", cases);
    for (int f = 0; f < F_N; f++)
        fprintf(stderr, "  %-34s %8lld calls %6lld differences\n", fname[f], calls[f], diffs[f]);
    fprintf(stderr, "objects difftest: %lld differences\n", total);
    return total ? 1 : 0;
}
