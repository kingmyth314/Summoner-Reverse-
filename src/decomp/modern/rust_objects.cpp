// The Rust port, round 3 (docs/future/rust-port.md, src/rust/notes/objects.md and objects-design.md, 2026-12-14): the
// glue of the module objects (game/objects.cpp; Rust owns the object slots and the item object pool) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_OBJECTS. Not original code.
//
// The data: objects.rs defines obj_slots, the two slot lists, num_objects, the handle counters, objects_initialized and
// item_obj_pool's bytes under their C names (the unit does not, in either Rust build). The pool's 1000 records and the
// spare are constructed here before main with placement new (as the original's eh vector constructor, static
// initialiser 203); their destructors are empty, so nothing runs at exit.
//
// --rust (RUST_OBJECTS): each of the 27 ported public names forwards to the Rust export rs_<name>; the C++ bodies,
// renamed cpp_<name> (members of the *_ob_cpp classes) in the unit, are linked but not called.
//
// --rust-check (RUST_OBJECTS_CHECK as well): one instance of the data (objects-design.md, section 1). The 14 compared
// functions run the Rust, then the C++ over the same memory restored from a snapshot, and return the C++ result:
//   - the getters (is_living, is_dead_type, is_gold, the two is_in_view, get_item, obj_from_handle, living_from_handle,
//     handle_to_index) write nothing (their callees: _stricmp, vector3::unrotate on a local, gr_cull_sphere: read
//     only, Observed 2026-12-14): the results are compared, no snapshot;
//   - obj_handle_base_next, obj_create, obj::link_new: the slots (24,000 bytes), both slot lists, the handle counter,
//     num_objects, the object's header, the list head and the old tail's link;
//   - container::remove_item / clear: the container and the in_container field of the items they unhook.
// The 13 trace-only functions run the C++ alone: they delete objects, run other units' frames (AI, movement,
// animation, doors, sounds), spawn objects and containers (pools), or deinit items (container::add_item's gold merge
// calls item_obj::deinit -> item_free). Only the outermost call compares (the depth guard).
#if defined(RUST_OBJECTS) && !defined(RUST_OBJECTS_RETIRED)   // round 15 stage 2: nothing of this file is left in the retired build

#include <new>
#include <stdint.h>
#include <string.h>
#include "engine/rust/objects_rust.h"
#include "engine/ai/ai.h"
#include "engine/characterinfo/characterinfo.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/gr/gr.h"
#include "vsdk/math/vector.h"
#include "summoner/summoner.h"
#include "summoner/multi/multi.h"
#define RG_SNAP_BYTES 65536
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

enum {
    F_UPDATE_FOOTSTEPS, F_OBJECTS_INIT, F_LINK_NEW, F_OBJ_CREATE, F_HANDLE_BASE_NEXT, F_FREE_ALL_THUNK, F_FREE_ALL,
    F_IS_LIVING, F_IS_DEAD_TYPE, F_ITEM_OBJ_SPAWN, F_LEVEL_ITEM_SPAWN, F_IS_GOLD, F_ITEM_IS_IN_VIEW,
    F_CONTAINER_IS_IN_VIEW, F_ADD_ITEM, F_REMOVE_ITEM, F_CLEAR, F_GET_ITEM,
    F_OBJ_FROM_HANDLE, F_LIVING_FROM_HANDLE, F_HANDLE_TO_INDEX, F_OBJECTS_RESET, F_LEVEL_START, F_DO_FRAME,
    F_DELETE_MARKED, F_MOVE_ALL, F_UPDATE_FRAME, F_COUNT
};
static_assert(F_COUNT == RS_OB_FUNCS, "rust_objects: the Rust counters follow this order");
static const char *const fn_names[F_COUNT] = {
    "living_entities_update_footsteps", "objects_init", "obj_link_new", "obj_create", "obj_handle_base_next",
    "objects_free_all_thunk", "objects_free_all", "obj_is_living", "obj_is_dead_type", "item_obj_spawn",
    "level_item_spawn", "obj_is_gold", "item_obj_is_in_view", "container_is_in_view", "container_add_item",
    "container_remove_item", "container_clear", "container_get_item", "obj_from_handle", "living_from_handle", "handle_to_index", "objects_reset",
    "living_entity_level_start", "objects_do_frame", "objects_delete_marked", "living_entities_move_all",
    "objects_update_frame",
};
// 1: check mode (both sides compared); 0: trace-only (the C++ alone in --rust-check).
static const unsigned char fn_checked[F_COUNT] = {
    0, 0, 1, 1, 1, 0, 0, 1, 1, 0, 0, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0,
};

// ---- The item object pool's construction (before main) --------------------------------------------------------------

#ifdef RUST_OBJECTS_RETIRED
// link-build --retire objects (round 15, 2026-12-23): the loop is Rust (rs_startup_item_obj_pool, startup/objects.rs), at the same place.
#include "engine/rust/startup_rust.h"
STARTUP_SLOT(item_obj_pool)
#else
static bool construct_item_obj_pool()
{
    unsigned char *p = (unsigned char *)item_obj_pool;
    for (int i = 0; i <= MAX_ITEM_OBJS; i++)   // the 1000 records and the spare (objects.rs)
        new (p + (size_t)i * sizeof(item_obj)) item_obj();
    return true;
}
static bool item_obj_pool_constructed = construct_item_obj_pool();
#endif

// ---- The shims (the Rust's calls out of the unit) -------------------------------------------------------------------

extern "C" {
#ifndef RUST_OBJECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ob_update_footsteps(Character *c) { c->update_footsteps(); }
void rs_cb_ob_move_frame(Character *c) { c->move_frame(); }
void rs_cb_ob_process_anim(Character *c, float frametime) { c->process_anim(frametime); }
#endif
void rs_cb_ob_deinit(obj *o) { o->deinit(); }
// objects_free_all's delete (obj's destructor is not virtual): ~obj, then free, as the unit's MODERN_BUILD form.
void rs_cb_ob_delete(obj *o)
{
    o->obj::~obj();
    ::operator delete(o);
}
// obj_create's error: the original's endless loop (VSDK_ERROR), with the unit's file name and line.
[[noreturn]] void rs_cb_ob_no_free_objects()
{
    VSDK_ERROR("D:\\projects\\Summoner\\pccode\\Engine\\Objects\\objects.cpp", 384,
               "No more free objects.  Please increase MAX_OBJECTS");
}
bool rs_cb_ob_mp_local_flag1() { return mp_local_player && (mp_local_player->flags & 1); }
#ifndef RUST_OBJECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void rs_cb_ob_items_init_pool() { items_init_pool(); }
void rs_cb_ob_living_entity_reset_tables() { living_entity_reset_tables(); }
void rs_cb_ob_cast_effect_tracks_reset() { cast_effect_tracks_reset(); }
void rs_cb_ob_ai_do_frame() { ai_do_frame(); }
bool rs_cb_ob_timer_elapsed(GameTimer *t) { return t->elapsed(); }
#endif
int rs_cb_ob_num_lobjs() { return num_lobjs; }
lobj *rs_cb_ob_lobj(int i) { return &lobjs[i]; }
#ifndef RUST_OBJECTS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int rs_cb_ob_pick_layer(lobj *l, const vector3 *pos, int r) { return l->pick_layer(pos, r); }
void rs_cb_ob_lobj_raycast(int i, lobj_ray *ray, lobj_hit *hit, bool clear) { lobj_raycast(i, ray, hit, clear); }
void rs_cb_ob_lobj_raycast_all(lobj_ray *ray, lobj_hit *hit) { lobj_raycast_all(ray, hit); }
void rs_cb_ob_door_update(lobj *l) { door_update(l); }
void rs_cb_ob_unrotate(vector3 *v, const matrix *m) { v->unrotate(*m); }
bool rs_cb_ob_gr_cull_sphere(const vector3 *pos, float radius, bool ignore_far) { return gr_cull_sphere(pos, radius, ignore_far); }
container *rs_cb_ob_container_obj_create(const vector3 *pos, float lock) { return container_obj_create(pos, lock); }
#endif
}

// ---- The counters' report (both modes) ------------------------------------------------------------------------------

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "objects", F_COUNT, fn_names, rs_objects_counters, fn_checked);
#ifdef RUST_OBJECTS_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif

#ifdef FIXED_BUILD
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report_extra(char *buf, size_t cap)
{
    snprintf(buf, cap, "; events: item pool full %llu, no free slot %llu", rs_objects_counters[RS_OB_FUNCS],
             rs_objects_counters[RS_OB_FUNCS + 1]);
}
static void rust_objects_atexit()
{
    char extra[160];
    report_extra(extra, sizeof extra);
    rg_report(&M, &fmt, check_build, "at exit", extra);
}
#ifndef RUST_OBJECTS_RETIRED   // reads the Rust's data from C++
// The layout of the Rust-owned data against the C++ declarations (objects-design.md, section 4).
static void layout_check()
{
    const long long *r = rs_objects_layout;
    bool ok = r[0] == (long long)sizeof(obj_slots) && r[1] == (long long)(sizeof(item_obj_pool) + sizeof(item_obj))
              && r[2] == (long long)sizeof(obj_slot) && r[3] == (long long)sizeof(item_obj) && r[4] == MAX_ITEM_OBJS + 1
              && ((uintptr_t)obj_slots & 15) == 0 && ((uintptr_t)item_obj_pool & 15) == 0;
    exp_log("rust objects: layout %s: Rust obj_slots %lld item_obj_pool %lld (%lld records of %lld), obj_slot %lld; "
            "C++ %zu / %zu + %zu / %zu; obj_slots at %p, item_obj_pool at %p, pool constructed %d", ok ? "same" : "differs",
            r[0], r[1], r[4], r[3], r[2], sizeof(obj_slots), sizeof(item_obj_pool), sizeof(item_obj), sizeof(obj_slot),
            (void *)obj_slots, (void *)item_obj_pool, (int)item_obj_pool_constructed);
}
#endif // RUST_OBJECTS_RETIRED
void rust_objects_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, rust_objects_atexit)) {
    case 1: {
        int n = 0;
        for (int f = 0; f < F_COUNT; f++)
            n += fn_checked[f];
        if (check_build)
            exp_log("rust objects: check mode (--rust-check): one instance of the Rust-owned data; %d functions compared "
                    "(Rust, then the C++ over the restored state; the C++ result is used), %d trace-only", n, F_COUNT - n);
        else
            exp_log("rust objects: --rust: the %d functions of objects.cpp run in Rust; Rust owns the object slots and "
                    "the item object pool", F_COUNT);
#ifndef RUST_OBJECTS_RETIRED
        layout_check();
#endif
        break;
    }
    case 2: {
        char extra[160];
        report_extra(extra, sizeof extra);
        rg_report(&M, &fmt, check_build, "5 s", extra);
        break;
    }
    }
}
#else
void rust_objects_frame() {}
#endif // FIXED_BUILD

void rust_objects_level_loaded() {}

// ---- The public names -------------------------------------------------------------------------------------------------

static obj_ob_cpp *cpp_ob(obj *o) { return RG_CPP_REF(obj_ob_cpp, o); }
static item_obj_ob_cpp *cpp_io(item_obj *o) { return RG_CPP_REF(item_obj_ob_cpp, o); }
static container_ob_cpp *cpp_ct(container *o) { return RG_CPP_REF(container_ob_cpp, o); }

#ifdef RUST_OBJECTS_CHECK
static rg_snapshot snap;
// A getter: both sides, the results compared, no snapshot (nothing is written).
#define PURE(F, T, RS, CPP, CK)                                                                                          \
    do {                                                                                                                \
        RG_NESTED(&M, F, CPP);                                                                                          \
        rg_check k;                                                                                                     \
        rg_begin(&k, &M, F);                                                                                            \
        T r_ = RS;                                                                                                      \
        M.cpp[F]++;                                                                                                     \
        T v_ = CPP;                                                                                                     \
        CK(&k, "result", r_, v_);                                                                                       \
        if (rg_end(&k))                                                                                                 \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                               \
        return v_;                                                                                                      \
    } while (0)
#define TRACE(F, RS, CPP) RG_TRACE_ONLY(&M, F, CPP)
#define SNAP_BEGIN(F, CPP)                                                                                               \
    RG_NESTED(&M, F, CPP);                                                                                              \
    rg_check k;                                                                                                         \
    rg_begin(&k, &M, F);                                                                                                \
    rg_snap_clear(&snap)
#define SNAP_END()                                                                                                       \
    rg_snap_compare(&snap, &k, true);                                                                                   \
    if (rg_end(&k))                                                                                                     \
        rg_log_diff(&k, "compared calls):%s", k.why)
// What the slot functions write: the slots, both lists, the handle counter, the object count.
static void snap_slots()
{
    rg_snap_add(&snap, "obj_slots", (void *)obj_slots, sizeof(obj_slots));
    RG_SNAP_VAR(&snap, obj_used_list);
    RG_SNAP_VAR(&snap, obj_free_list);
    RG_SNAP_VAR(&snap, obj_handle_next);
    RG_SNAP_VAR(&snap, num_objects);
}
#else
#define PURE(F, T, RS, CPP, CK) return RS
#define TRACE(F, RS, CPP) return RS
#endif

void living_entities_update_footsteps() { TRACE(F_UPDATE_FOOTSTEPS, rs_living_entities_update_footsteps(), cpp_living_entities_update_footsteps()); }
void objects_init() { TRACE(F_OBJECTS_INIT, rs_objects_init(), cpp_objects_init()); }

void obj::link_new(int type)
{
#ifdef RUST_OBJECTS_CHECK
    SNAP_BEGIN(F_LINK_NEW, cpp_ob(this)->cpp_link_new(type));
    snap_slots();
    rg_snap_add(&snap, "this", (void *)this, sizeof(obj));
    rg_snap_add(&snap, "obj_active_list", (void *)&obj_active_list, sizeof(obj));
    rg_snap_add(&snap, "tail->next", (void *)&obj_active_list.prev->next, sizeof(obj *));
    rg_snap_save(&snap);
    rs_obj_link_new(this, type);
    rg_snap_mid(&snap);
    M.cpp[F_LINK_NEW]++;
    cpp_ob(this)->cpp_link_new(type);
    SNAP_END();
#else
    rs_obj_link_new(this, type);
#endif
}

int obj_create(obj *o)
{
#ifdef RUST_OBJECTS_CHECK
    SNAP_BEGIN(F_OBJ_CREATE, cpp_obj_create(o));
    snap_slots();
    if (o)
        rg_snap_add(&snap, "o->handle..net_handle", (void *)&o->handle, offsetof(obj, net_handle) + 4 - offsetof(obj, handle));
    rg_snap_save(&snap);
    int r = rs_obj_create(o);
    rg_snap_mid(&snap);
    M.cpp[F_OBJ_CREATE]++;
    int v = cpp_obj_create(o);
    rg_ck_i(&k, "result", r, v);
    SNAP_END();
    return v;
#else
    return rs_obj_create(o);
#endif
}

int obj_handle_base_next()
{
#ifdef RUST_OBJECTS_CHECK
    SNAP_BEGIN(F_HANDLE_BASE_NEXT, cpp_obj_handle_base_next());
    RG_SNAP_VAR(&snap, obj_handle_next);
    rg_snap_save(&snap);
    int r = rs_obj_handle_base_next();
    rg_snap_mid(&snap);
    M.cpp[F_HANDLE_BASE_NEXT]++;
    int v = cpp_obj_handle_base_next();
    rg_ck_i(&k, "result", r, v);
    SNAP_END();
    return v;
#else
    return rs_obj_handle_base_next();
#endif
}

void objects_free_all_thunk() { TRACE(F_FREE_ALL_THUNK, rs_objects_free_all_thunk(), cpp_objects_free_all_thunk()); }
void objects_free_all() { TRACE(F_FREE_ALL, rs_objects_free_all(), cpp_objects_free_all()); }
bool obj::is_living() { PURE(F_IS_LIVING, bool, rs_obj_is_living(this), cpp_ob(this)->cpp_is_living(), rg_ck_i); }
bool obj::is_dead_type() { PURE(F_IS_DEAD_TYPE, bool, rs_obj_is_dead_type(this), cpp_ob(this)->cpp_is_dead_type(), rg_ck_i); }

item_obj *item_obj_spawn(item_info *item, const vector3 *pos, const matrix *orient, int count, int level_item, int layer)
{
    TRACE(F_ITEM_OBJ_SPAWN, rs_item_obj_spawn(item, pos, orient, count, level_item, layer),
          cpp_item_obj_spawn(item, pos, orient, count, level_item, layer));
}
container *level_item_spawn(item_info *item, const vector3 *pos, const matrix *orient, int count, int level_item, int layer)
{
    TRACE(F_LEVEL_ITEM_SPAWN, rs_level_item_spawn(item, pos, orient, count, level_item, layer),
          cpp_level_item_spawn(item, pos, orient, count, level_item, layer));
}
int item_obj::is_gold() { PURE(F_IS_GOLD, int, rs_item_obj_is_gold(this), cpp_io(this)->cpp_is_gold(), rg_ck_i); }
bool item_obj::is_in_view() { PURE(F_ITEM_IS_IN_VIEW, bool, rs_item_obj_is_in_view(this), cpp_io(this)->cpp_is_in_view(), rg_ck_i); }
bool container::is_in_view()
{
    PURE(F_CONTAINER_IS_IN_VIEW, bool, rs_container_is_in_view(this), cpp_ct(this)->cpp_is_in_view(), rg_ck_i);
}
void container::add_item(item_obj *it) { TRACE(F_ADD_ITEM, rs_container_add_item(this, it), cpp_ct(this)->cpp_add_item(it)); }

void container::remove_item(item_obj *it)
{
#ifdef RUST_OBJECTS_CHECK
    SNAP_BEGIN(F_REMOVE_ITEM, cpp_ct(this)->cpp_remove_item(it));
    rg_snap_add(&snap, "container", (void *)this, sizeof(container));
    if (it)
        rg_snap_add(&snap, "it->in_container", (void *)&it->in_container, sizeof(container *));
    rg_snap_save(&snap);
    rs_container_remove_item(this, it);
    rg_snap_mid(&snap);
    M.cpp[F_REMOVE_ITEM]++;
    cpp_ct(this)->cpp_remove_item(it);
    SNAP_END();
#else
    rs_container_remove_item(this, it);
#endif
}

void container::clear()
{
#ifdef RUST_OBJECTS_CHECK
    SNAP_BEGIN(F_CLEAR, cpp_ct(this)->cpp_clear());
    rg_snap_add(&snap, "container", (void *)this, sizeof(container));
    if (num_items > 0 && num_items <= MAX_CONTAINER_ITEMS)
        for (int i = 0; i < num_items; i++)
            rg_snap_add(&snap, "items[i]->in_container", (void *)&items[i]->in_container, sizeof(container *));
    rg_snap_save(&snap);
    rs_container_clear(this);
    rg_snap_mid(&snap);
    M.cpp[F_CLEAR]++;
    cpp_ct(this)->cpp_clear();
    SNAP_END();
#else
    rs_container_clear(this);
#endif
}

item_obj *container::get_item(int i) { PURE(F_GET_ITEM, item_obj *, rs_container_get_item(this, i), cpp_ct(this)->cpp_get_item(i), rg_ck_p); }

obj *obj_from_handle(int handle) { PURE(F_OBJ_FROM_HANDLE, obj *, rs_obj_from_handle(handle), cpp_obj_from_handle(handle), rg_ck_p); }
Character *living_from_handle(int handle)
{
    PURE(F_LIVING_FROM_HANDLE, Character *, rs_living_from_handle(handle), cpp_living_from_handle(handle), rg_ck_p);
}
int handle_to_index(int handle) { PURE(F_HANDLE_TO_INDEX, int, rs_handle_to_index(handle), cpp_handle_to_index(handle), rg_ck_i); }
void objects_reset() { TRACE(F_OBJECTS_RESET, rs_objects_reset(), cpp_objects_reset()); }
void living_entity_level_start() { TRACE(F_LEVEL_START, rs_living_entity_level_start(), cpp_living_entity_level_start()); }
void objects_do_frame() { TRACE(F_DO_FRAME, rs_objects_do_frame(), cpp_objects_do_frame()); }
void objects_delete_marked() { TRACE(F_DELETE_MARKED, rs_objects_delete_marked(), cpp_objects_delete_marked()); }
void living_entities_move_all() { TRACE(F_MOVE_ALL, rs_living_entities_move_all(), cpp_living_entities_move_all()); }
void objects_update_frame() { TRACE(F_UPDATE_FRAME, rs_objects_update_frame(), cpp_objects_update_frame()); }
#ifdef RUST_OBJECTS_RETIRED
obj::~obj() { rs_obj_dtor(this); }   // link-build --retire objects (round 15): the C++ body (empty) is compiled out
#endif

#endif // RUST_OBJECTS

#if defined(RUST_OBJECTS) && defined(RUST_OBJECTS_RETIRED)   // the start-up slot of Rust data stays in its place in the link order
#include "engine/rust/startup_rust.h"
STARTUP_SLOT(item_obj_pool)
#endif
