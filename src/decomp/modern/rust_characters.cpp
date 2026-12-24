// The Rust port, round 3 (docs/future/rust-port.md, 2026-12-14): the glue of the module characters (the character
// pool living_entity_pool of game/living_entity.cpp; Rust owns the data) for tools/link-build.mjs --rust /
// --rust-check. Empty without RUST_CHARACTERS. Not original code.
// Design: src/rust/notes/characters-design.md; notes: src/rust/notes/characters.md; the Rust:
// src/rust/pathfinding/src/characters.rs.
//
// - Both Rust builds (one library): the pool's storage is the Rust static living_entity_pool; living_entity.cpp
//   constructs and destroys the records in it (its characters_pool_lifetime object) and every C++ unit uses them
//   through Character * as before.
// - --rust: living_entity_create forwards to the Rust (rs_living_entity_create), which calls the C++ members and
//   functions through the rs_cb_characters_* shims below.
// - --rust-check: one instance (the records are written by the whole game, so there can be no second copy).
//   living_entity_create runs the C++ (it changes the world and cannot run twice; trace-only), and compares the
//   pure parts with the Rust on the same memory: the Rust's free-slot scan before the call against the slot the C++
//   took, and the Rust's name search after it (the new record skipped: Character::init clears its name) against the
//   name the C++ gave.
// - Both builds: the layout (static_asserts here; at the first frame the Rust's constants and the pool's address
//   against offsetof and &living_entity_pool), and the audit at every level load and every 5 s: the pool's records
//   in use and both living lists (length, pool members, the sum of their slots) walked by the Rust with its offsets
//   and by the C++ through the struct.
// Differences go to experimental.log ("rust characters: <name> differs ..."), counters every 5 s and at exit.
#if defined(RUST_CHARACTERS) && !defined(RUST_CHARACTERS_RETIRED)   // round 15 stage 2: nothing of this file is left in the retired build

#include <stddef.h>
#include <string.h>
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/ai/ai.h"
#include "engine/ai/pathfinding.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/plainstring.h"
#include "engine/rust/characters_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// Character has a vtable, so offsetof is "conditionally supported"; clang computes it exactly (the layout is fixed).
#pragma clang diagnostic ignored "-Winvalid-offsetof"

// ---- The layout proof (compile time) ---------------------------------------------------------------------------------
static_assert(sizeof(Character) == RS_CHAR_SIZE, "Character size (characters.rs CHAR_SIZE)");
static_assert(alignof(Character) == RS_CHAR_ALIGN, "Character alignment");
static_assert(16 % alignof(Character) == 0, "the Rust storage's 16-byte alignment covers Character's");
static_assert(sizeof(Character) * MAX_LIVING_ENTITIES == 365400, "pool bytes");
static_assert((sizeof(Character) * MAX_LIVING_ENTITIES + 15) / 16 * 16 == RS_POOL_TYPE_BYTES, "pool type bytes");
static_assert(offsetof(Character, type) == RS_CHAR_OFF_TYPE, "type");
static_assert(offsetof(Character, pos) == RS_CHAR_OFF_POS, "pos");
static_assert(offsetof(Character, pos) + offsetof(vector3, y) == RS_CHAR_OFF_POS_Y, "pos.y");
static_assert(offsetof(Character, name) == RS_CHAR_OFF_NAME && sizeof(((Character *)0)->name) == 0x20, "name");
static_assert(offsetof(Character, live_next) == RS_CHAR_OFF_LIVE_NEXT, "live_next");
static_assert(offsetof(Character, ai) + offsetof(ai_state, flags) == RS_CHAR_OFF_AI_FLAGS, "ai.flags");
static_assert(sizeof(((ai_state *)0)->flags) == 4, "ai.flags size");
static_assert(offsetof(Character, ground_face) == RS_CHAR_OFF_GROUND_FACE && sizeof(((Character *)0)->ground_face) == 2,
              "ground_face");
static_assert(offsetof(Character, layer) == RS_CHAR_OFF_LAYER, "layer");
static_assert(offsetof(Character, info) == RS_CHAR_OFF_INFO, "info");
static_assert(offsetof(char_info, name) == RS_INFO_OFF_NAME, "char_info::name");
static_assert(offsetof(char_info, size) == RS_INFO_OFF_SIZE, "char_info::size");

// ---- The shims the Rust calls ------------------------------------------------------------------------------------------
extern "C" void rs_cb_characters_init(Character *c, int type, int info_index, const vector3 *pos, const matrix *orient,
                                      bool a, int level)
{
    c->init(type, info_index, pos, orient, a, level);
}
#ifndef RUST_CHARACTERS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
extern "C" void rs_cb_characters_ai_reset(Character *c) { c->ai.reset(); }
extern "C" void rs_cb_characters_set_name(Character *c, const char *name) { c->set_name(name); }
extern "C" bool rs_cb_characters_find_nearest(vector3 *pos, int size, int layer)
{
    return pf_find_nearest_navigable_point(pos, size, layer);
}
extern "C" void rs_cb_characters_find_ground(Character *c) { c->find_ground(); }
#endif
extern "C" void rs_cb_characters_pos_to_string(char *dest, int size, const vector3 *pos, int precision)
{
    vector3_to_string_buf(dest, size, pos, precision);
}
// living_entity_create's VSDK_ERROR (line 8424 of the original file; the text as the C++'s, typo included).
extern "C" void rs_cb_characters_error_full()
{
    DebugError("D:\\projects\\Summoner\\pccode\\Engine\\Objects\\living_entity.cpp", 8424,
               "No more space for living entities.  Please increase MAX_LIVING_ENTIITES in living_entity.cpp");
}

// ---- The module record and the report -----------------------------------------------------------------------------------
static const char *const fn_names[RS_CH_FN_COUNT] = { "living_entity_create", "first_free", "pick_name", "audit" };
// The check build: create is trace-only (C++ alone); first_free, pick_name and the audit are compared.
static const unsigned char fn_checked[RS_CH_FN_COUNT] = { 0, 1, 1, 1 };
RG_COUNTERS(RS_CH_FN_COUNT);
RG_MODULE(M, "characters", RS_CH_FN_COUNT, fn_names, rs_characters_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_CHARACTERS_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
#ifndef RUST_CHARACTERS_RETIRED
static bool layout_ok;
#endif

static void report(const char *when)
{
    char extra[200];
#ifdef RUST_CHARACTERS_RETIRED
    const char *layout_text = "not checked (retired)";
#else
    const char *layout_text = layout_ok ? "same" : "DIFFERS";
#endif
    snprintf(extra, sizeof extra, "; audit %llu runs, %llu differ; layout %s; events: pool full %llu, name over 63 %llu",
             fn_checks[RS_CH_AUDIT], fn_diffs[RS_CH_AUDIT], layout_text,
             rs_characters_counters[RS_CH_EV_FULL], rs_characters_counters[RS_CH_EV_NAME_LONG]);
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }

#ifndef RUST_CHARACTERS_RETIRED   // the C++'s reads of the pool (Rust data): the run-time layout check and the audit
// The layout at run time: the Rust's constants and its pool address against the C++'s.
static void check_layout()
{
    static const long long want[RS_LAYOUT_COUNT] = {
        (long long)sizeof(Character), (long long)alignof(Character), (long long)offsetof(Character, type),
        (long long)offsetof(Character, pos), (long long)(offsetof(Character, pos) + offsetof(vector3, y)),
        (long long)offsetof(Character, name), (long long)offsetof(Character, live_next),
        (long long)(offsetof(Character, ai) + offsetof(ai_state, flags)), (long long)offsetof(Character, ground_face),
        (long long)offsetof(Character, layer), (long long)offsetof(Character, info), (long long)offsetof(char_info, name),
        (long long)offsetof(char_info, size), RS_POOL_TYPE_BYTES, 16, 0,
    };
    long long got[RS_LAYOUT_COUNT];
    int n = rs_characters_layout(got, RS_LAYOUT_COUNT);
    layout_ok = n == RS_LAYOUT_COUNT;
    for (int i = 0; i < RS_LAYOUT_COUNT - 1 && layout_ok; i++)
        if (got[i] != want[i]) {
            exp_log("rust characters: layout differs at entry %d: Rust %lld, C++ %lld", i, got[i], want[i]);
            layout_ok = false;
        }
    if (layout_ok && got[RS_LAYOUT_COUNT - 1] != (long long)(size_t)&living_entity_pool[0]) {
        exp_log("rust characters: layout differs: the Rust pool at %llx, the C++'s living_entity_pool at %p",
                got[RS_LAYOUT_COUNT - 1], (void *)&living_entity_pool[0]);
        layout_ok = false;
    }
    exp_log("rust characters: layout %s (Character %u bytes, pool %u bytes at %p, Rust type %d bytes)",
            layout_ok ? "same on both sides" : "DIFFERS", (unsigned)sizeof(Character),
            (unsigned)sizeof(living_entity_pool), (void *)&living_entity_pool[0], RS_POOL_TYPE_BYTES);
}

// The C++ side of the audit (rs_characters_audit's eight values, through the struct).
static void cpp_audit(long long *out)
{
    long long used = 0;
    for (int i = 0; i < MAX_LIVING_ENTITIES; i++)
        if (living_entity_pool[i].type != 0)
            used++;
    out[0] = used;
    long long capped = 0;
    Character *heads[2] = { &living_list, &living_list_inactive };
    for (int h = 0; h < 2; h++) {
        long long len = 0, in_pool = 0, sum = 0;
        int steps = 0;
        for (Character *o = heads[h]->live_next; o != heads[h] && o != NULL; o = o->live_next) {
            if (steps == 1000) {
                capped = 1;
                break;
            }
            steps++;
            len++;
            if (o >= &living_entity_pool[0] && o < &living_entity_pool[MAX_LIVING_ENTITIES]) {
                in_pool++;
                sum += (o - &living_entity_pool[0]) + 1;
            }
        }
        out[1 + h * 3] = len;
        out[2 + h * 3] = in_pool;
        out[3 + h * 3] = sum;
    }
    out[7] = capped;
}

static void audit(const char *when)
{
    static const char *const what[8] = { "in use", "living_list length", "living_list pool records", "living_list slot sum",
                                         "inactive length", "inactive pool records", "inactive slot sum", "walk capped" };
    long long r[8], k[8];
    rg_check c;
    rg_begin(&c, &M, RS_CH_AUDIT);
    rs_characters_audit(r);
    M.cpp[RS_CH_AUDIT]++;
    cpp_audit(k);
    for (int i = 0; i < 8; i++)
        rg_ck_i(&c, what[i], r[i], k[i]);
    if (rg_end(&c))
        rg_log_diff(&c, "audits) at %s:%s", when, c.why);
}
#endif // RUST_CHARACTERS_RETIRED

void rust_characters_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1) {
        exp_log("rust characters: %s; the pool's storage is Rust's (living_entity_pool)",
                check ? "check mode (--rust-check)" : "--rust");
#ifndef RUST_CHARACTERS_RETIRED
        check_layout();
        audit("first frame");
#endif
    }
    if (r == 2) {
#ifndef RUST_CHARACTERS_RETIRED
        audit("5 s");
#endif
        report("5 s");
    }
}
#ifndef RUST_CHARACTERS_RETIRED
void rust_characters_level_loaded() { audit("level load"); }
#else
void rust_characters_level_loaded() {}
#endif

#ifdef RUST_CHARACTERS_RETIRED
// link-build --retire characters (round 15, 2026-12-23): the constructor's and the destructor's bodies in Rust; the bases, the members
// and the virtual table stay the compiler's here, as object_life's device does (src/rust/notes/object_life.md).
Character::Character() { rs_characters_ctor(this); }
Character::~Character() { rs_characters_dtor(this); }
#endif

// ---- The public living_entity_create ------------------------------------------------------------------------------------
#ifndef RUST_CHARACTERS_CHECK
Character *living_entity_create(int type, int info_index, const vector3 *pos, const matrix *orient, bool a, int layer,
                                int level, int unused, bool placed)
{
    return rs_living_entity_create(type, info_index, pos, orient, a, layer, level, unused, placed);
}
#else
Character *living_entity_create(int type, int info_index, const vector3 *pos, const matrix *orient, bool a, int layer,
                                int level, int unused, bool placed)
{
    // The Rust's scan on the pool as the C++ will find it (a pure read), then the C++ alone.
    int rs_slot = rs_characters_first_free();
    M.cpp[RS_CH_CREATE]++;
    Character *c = cpp_living_entity_create(type, info_index, pos, orient, a, layer, level, unused, placed);
    rg_check k;
    rg_begin(&k, &M, RS_CH_FIRST_FREE);
    M.cpp[RS_CH_FIRST_FREE]++;
    rg_ck_i(&k, "slot", rs_slot, (long long)(c - &living_entity_pool[0]));
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    // The Rust's name search over living_list as it is now, the new record skipped.
    rg_begin(&k, &M, RS_CH_PICK_NAME);
    char nm[256];
    int n = rs_characters_pick_name(c->info->name, c, nm, (int)sizeof nm);
    M.cpp[RS_CH_PICK_NAME]++;
    if (strcmp(nm, c->name) != 0)
        rg_note(&k, " name rs \"%s\" (#%d) cpp \"%.32s\";", nm, n, c->name);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return c;
}
#endif

#endif // RUST_CHARACTERS
