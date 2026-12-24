// repro.cpp - repeatable runs in the 64-bit host (docs/future/repeatable-runs.md, 2026-12-12). Not original source.
//
// experimental/repro.cpp holds the fixed seed, the fixed frame time and the epoch (a save load = frame 0); this file
// adds what needs the host or the game's structures:
//   - rand / srand of our own (64-bit only): the C runtime's own algorithm (holdrand * 214013 + 2531011, bits 16-30)
//     and, as there, one state per thread starting at 1, so the game plays exactly as with the CRT's; but the game
//     thread's state and call count can be read, for the trace.
//   - [Debug] StateTrace=1: one line per game frame from the first epoch on, in agent\statetrace.txt (or
//     [Debug] StateTraceFile, a path relative to the game folder):
//       F <frame> r <rand state> <rand calls> t <ticker> <real-time ticker> <unpaused ms> s <state> <screen> <flags>
//         h <all> c <camera> p <party> l <living> <count> o <objects> <count>
//     The tickers count from the epoch. Each hash is FNV-1a (64 bits) over fields read by member, never over pointers
//     (heap addresses differ between runs): living characters (handle, type, name, position, orientation, HP, AP,
//     flags, layer, move serial, AI mode / sub-mode / target / travel point, velocity, speed), the party (the same,
//     type 7 only), the other objects (handle, type, position, orientation, flags), the camera (eye position and
//     orientation, level_time). "h" covers all of them, the clocks and the rand state.
//     Widened on 2026-12-13 (for the parallel Rust ports: combat, the Undead Rider AI, the camera, matrix, the Khosani
//     lab script), six more hashes at the end of the F line: a <ai> k <combat> x <status, spells> i <inventory>
//     g <story> v <level>. a: each character's AI record (modes, pending modes, flags, targets, the five goals, the
//     timers, the path state, the attack slots); k: its living_combat record, level, XP, team; x: its 18 status slots
//     and the AP timer, plus the spell missiles, spell effects, cast-effect tracks, cooldowns and global spell timers;
//     i: gold, the party inventory, the party's equipment; g: the save's per-level flag / int / float blocks (with the
//     automap bits), conversation bits, quest flags, door bits, level item list, the joined flags; v: the level's
//     script objects, triggers, doors (state, timer, orientation) and level objects' flags. The camera hash now
//     also holds the camera's own state (mode, flags, yaw, zoom, elevation, look-at, follow eye, history ...).
//     GameTimers are hashed as the time left (value - ticker), so their absolute values do not matter. The full
//     dump adds A (per character), M, I, S, P (per script object), V and C lines. "# cost" comment lines give the
//     trace's own wall time per frame. Not read: the per-boss records in the boss units (e.g. the Undead Rider's
//     `ghost`) and the level scripts' own .bss (the Khosani lab's puzzle grid): their effects reach the hashes above.
//     Every StateTraceEvery frames (default 60; 0 = never), and every frame from StateTraceDumpFrom to StateTraceDumpTo,
//     a readable dump of the same fields follows its F line ("D <frame> L|O|G ..."), floats as %.9g (exact), so
//     tools/trace-diff.mjs can name the object and the field that differ. StateTraceLast=N: no lines after frame N.
//     StateTraceRand=1: an "R <frame> <count> a<b<c ..." line per frame with the callers (three levels, image
//     offsets for the exe's .map) of each rand call of the game thread, to find a call one run makes and the other
//     does not (it found the footstep pitch, game/living_entity.cpp, on 2026-12-12).
//   - the hook of GameTick's frame boundary: the trace line, then the agent's frame-numbered commands (agent.cpp).
#include <windows.h>
#include <stdio.h>
#include <string.h>
#include <stdarg.h>
#include <io.h>
#include "modern/modern.h"
#include "modern/repro_rand.h"
#include "modern/repro_time.h"
#include "experimental/experimental.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/interface/interface.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/camera/camera.h"
#include "engine/ai/ai.h"
#include "engine/combat/combat.h"
#include "engine/objects/items.h"
#include "engine/spells/spells.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "engine/ai/unnamed_avoidance_0x4a6710.h"
#include "summoner/player/player.h"
#include <limits.h>
#include <math.h>
#include <stdlib.h>

#ifdef RUST_HARNESS
// The Rust port, round 6 (src/rust/notes/harness.md): the public entry points are modern/rust_harness.cpp's, which pick
// this C++ harness or the Rust one by [Debug] RustHarness. rand / srand stay here in every case.
#define modern_repro_init cpp_modern_repro_init
#define modern_repro_flush cpp_modern_repro_flush
#define modern_agent_frame cpp_modern_agent_frame
#endif

// Round 15 stage 1 (harness, 2026-12-23; src/rust/notes/harness_r15.md): rand / srand, the accessors, the clock, the file dates, the
// alloc note and the planted crash are also Rust (src/rust/pathfinding/src/repro_host/), RUST_REPRO_HOST; the public names are the
// Rust's and these are its reference side, cpp_*. [Debug] RustHarness picks the side of all but the alloc note (0 this C++, 1 the
// Rust, 2 both compared), RustTraces that of the alloc note. Under RUST_HARNESS_RETIRED (--retire harness) only the script
// variables' table stays (data, stage 2). REPRO_HOST_ONLY: tools/rust-harness_r15-difftest.mjs, these parts without the trace.
#ifdef RUST_REPRO_HOST
#define rand cpp_repro_rand
#define srand cpp_repro_srand
#define repro_rand_get cpp_repro_rand_get
#define repro_rand_set cpp_repro_rand_set
#define modern_repro_time cpp_modern_repro_time
#define modern_repro_stamp cpp_modern_repro_stamp
#define modern_alloc_note cpp_modern_alloc_note
#define modern_plant_crash_init cpp_modern_plant_crash_init
#define REPRO_RAND_SKIP 2       // the Rust's rand is one frame more between the game's call and this one
extern "C" void repro_rand_get(repro_rand_state *s);
extern "C" void repro_rand_set(const repro_rand_state *s);
extern "C" time_t modern_repro_time(time_t *t);
#else
#define REPRO_RAND_SKIP 1
#endif
#ifndef RUST_HARNESS_RETIRED

#ifdef _WIN64
// ---- rand / srand (the CRT's algorithm, per thread) ----
static thread_local unsigned int repro_holdrand = 1;
static thread_local unsigned int repro_rand_calls;
// [Debug] StateTraceRand=1: the callers of the game thread's rand calls, per frame ("R" lines of the trace), to find
// the call that one run makes and the other does not.
static volatile DWORD rand_log_tid;
static unsigned int rand_log[256][3];
static int rand_log_n;

extern "C" void __cdecl srand(unsigned int seed)
{
    repro_holdrand = seed;
}

extern "C" int __cdecl rand(void)
{
    repro_rand_calls++;
    if (rand_log_tid && GetCurrentThreadId() == rand_log_tid) {
        if (rand_log_n < 256) {
            // three callers up (rand is mostly reached through frand / frand_range / SetRandomTimeout)
            void *bt[3] = { 0, 0, 0 };
            RtlCaptureStackBackTrace(REPRO_RAND_SKIP, 3, bt, NULL);
            for (int i = 0; i < 3; i++)
                rand_log[rand_log_n][i] = bt[i] ? (unsigned int)((char *)bt[i] - (char *)GetModuleHandleA(NULL)) : 0;
        }
        rand_log_n++;
    }
    repro_holdrand = repro_holdrand * 214013u + 2531011u;
    return (int)((repro_holdrand >> 16) & 0x7fff);
}

static unsigned int rand_state() { return repro_holdrand; }
static unsigned int rand_calls() { return repro_rand_calls; }

// The accessor for the Rust port's check mode (modern/repro_rand.h, 2026-12-13): the state, the call count and the
// frame's rand log length, saved and restored together, so a side that ran first and was undone leaves no trace.
extern "C" void repro_rand_get(repro_rand_state *s)
{
    s->holdrand = repro_holdrand;
    s->calls = repro_rand_calls;
    s->log_n = rand_log_n;
}
extern "C" void repro_rand_set(const repro_rand_state *s)
{
    repro_holdrand = s->holdrand;
    repro_rand_calls = s->calls;
    if (!rand_log_tid || GetCurrentThreadId() == rand_log_tid)   // the log counts the game thread's calls only
        rand_log_n = s->log_n;
}
#ifdef RUST_HARNESS
// The rand log for the Rust trace (RustHarness 1: it starts and resets the log; 2: it only reads it).
extern "C" unsigned int (*const harness_rand_log)[3] = rand_log;
extern "C" int *const harness_rand_log_n = &rand_log_n;
extern "C" volatile DWORD *const harness_rand_log_tid = &rand_log_tid;
#endif
#else
static unsigned int rand_state() { return 0; }   // the 32-bit clang build keeps the CRT's (state not readable)
static unsigned int rand_calls() { return 0; }
static volatile DWORD rand_log_tid;
static unsigned int rand_log[1][3];
static int rand_log_n;
#endif

// ---- the save screen's clock (round 9, helper_trace, 2026-12-17; modern/repro_time.h) ----
// time() everywhere, except under repeatable runs ([Debug] FixedFrameTime: exp_repro_clock_on), where it is a fixed
// date plus the virtual clock's whole seconds. Every call is logged (summonerfix.log), so a run shows which clock the
// save screen read. Not renamed under RUST_HARNESS: one clock for both harnesses.
extern "C" time_t modern_repro_time(time_t *t)
{
#ifdef FIXED_BUILD
    if (exp_repro_clock_on()) {
        time_t v = (time_t)REPRO_TIME_FIXED_BASE + (time_t)exp_repro_timer_get(1);
        if (t)
            *t = v;
        modern_log("repro time: fixed %lld (FixedFrameTime)", (long long)v);
        return v;
    }
#endif
    time_t v = time(t);
    modern_log("repro time: real %lld", (long long)v);
    return v;
}

// The date of a file the game has just written (repro_time.h). What is buffered is written first; a file time set through
// the handle then stays when the handle closes (nothing is written after it).
extern "C" void modern_repro_stamp(FILE *fp)
{
#if defined(FIXED_BUILD) && defined(_WIN64)
    if (!fp || !exp_repro_clock_on())
        return;
    fflush(fp);
    unsigned long long t = ((unsigned long long)modern_repro_time(NULL) + 11644473600ull) * 10000000ull;
    FILETIME ft = { (DWORD)t, (DWORD)(t >> 32) };
    if (!SetFileTime((HANDLE)_get_osfhandle(_fileno(fp)), NULL, NULL, &ft))
        modern_log("repro time: a file's date could not be set (error %lu)", GetLastError());
#else
    (void)fp;
#endif
}
#endif // RUST_HARNESS_RETIRED

#if defined(FIXED_BUILD) && !defined(REPRO_HOST_ONLY)
#ifndef RUST_HARNESS_RETIRED

void modern_agent_frame(int frame);   // agent.cpp

// ---- the trace ----
static FILE *trace_file;
static int trace_on, trace_every = 60, trace_from = -1, trace_to = -1, trace_last, trace_rand;
static char trace_path[MAX_PATH];

struct fnv {
    unsigned long long h;
    fnv() : h(1469598103934665603ull) {}
    void bytes(const void *p, size_t n)
    {
        const unsigned char *b = (const unsigned char *)p;
        for (size_t i = 0; i < n; i++) {
            h ^= b[i];
            h *= 1099511628211ull;
        }
    }
    void i(int v) { bytes(&v, 4); }
    void u(unsigned v) { bytes(&v, 4); }
    void f(float v) { bytes(&v, 4); }
    void fs(const float *v, int n) { bytes(v, (size_t)n * 4); }
    // (strnlen by hand: the 32-bit clang build uses VC6's headers, which have none; fixed 2026-12-13)
    void s(const char *t) { size_t n = 0; while (n < 64 && t[n]) n++; bytes(t, n); }
    // a block of memory, a 64-bit word at a time (the save's flag blocks: tens of KB per frame)
    void blob(const void *p, size_t n)
    {
        const unsigned char *b = (const unsigned char *)p;
        size_t k = 0;
        for (; k + 8 <= n; k += 8) {
            unsigned long long w;
            memcpy(&w, b + k, 8);
            h ^= w;
            h *= 1099511628211ull;
            h ^= h >> 29;
        }
        bytes(b + k, n - k);
    }
};

// ---- the widened trace (2026-12-13): AI, combat, status effects and spells, inventory, story state ----
// A GameTimer holds the ticker value at which it expires (-1 invalid); the trace takes the time left, which does
// not depend on the ticker's value at the epoch.
static int trem(const GameTimer &t) { return t.value == -1 ? INT_MIN : t.value - Timestamp_ticker; }
static int item_type_index(const item_info *it)
{
    return it && it->type ? (int)(it->type - item_types) : -1;
}

static void hash_ai(fnv &h, Character *o)
{
    ai_state &a = o->ai;
    h.i(o->handle);
    h.i(a.mode); h.i(a.submode); h.i(a.prev_mode); h.i(a.prev_submode); h.i(a.pending_mode); h.i(a.pending_submode);
    h.i(a.combat_style); h.i(a.priority); h.u(a.flags); h.i(a.target); h.i(a.prev_target);
    h.fs(&a.approach_pos.x, 3); h.i(a.approach_layer); h.f(a.attack_range); h.i(a._unk48);
    h.fs(&a.cast_point.x, 3); h.i(a.cast_arg); h.f(a.wander_radius); h.i(a._unk7c); h.i(a.mode_target);
    h.i(a.cur_goal); h.i(a.emerge_move); h.i(a.disable_ms); h.i(a.path_started); h.i(a.path_step);
    h.u(a.path_flags); h.fs(&a.path_start.x, 3);
    h.i(trem(a.timer)); h.i(trem(a.timer30)); h.i(trem(a.timer3c)); h.i(trem(a.timer40)); h.i(trem(a.timer44));
    h.i(trem(a.timer19c)); h.i(trem(a.disable_timer)); h.i(trem(a.perception_timer)); h.i(trem(a.timer224));
    h.i(trem(a.path_timer_a)); h.i(trem(a.path_timer_b));
    for (int g = 0; g < 5; g++) {
        ai_goal &q = a.goals[g];
        h.i(q.type); h.u(q.flags); h.i(q.id); h.f(q.time); h.i(q.priority); h.fs(&q.pos.x, 3); h.i(q.layer);
        h.i(q.spell); h.i(q.target); h.f(q.arg);
    }
    for (int s = 0; s < 8; s++)
        h.i(a.attack_point_users[s]);
}

static void hash_combat(fnv &h, Character *o)
{
    living_combat &c = o->combat;
    h.i(o->handle);
    h.i(c.target); h.i(c.timer == -1 ? INT_MIN : c.timer - Timestamp_ticker); h.i(c.state); h.i(c.move_variant); h.u(c.chain_learn);
    h.i(c.chain_count); h.i(c.chain_index); h.i(c.last_chain_skill); h.u(c.attack_turn); h.i(c.anim);
    h.i(c.chain_skill); h.i(c.skill); h.i(c.hits); h.i(c.flinch_anim); h.f(c.pos_mod); h.f(c.cooldown);
    h.u(c.backstab_full);
    h.i(o->level); h.i(o->xp); h.i(o->team); h.f(o->base_max_hp); h.i(o->base_max_ap); h.u(o->hit_by_party);
}

static void hash_status(fnv &h, Character *o)
{
    h.i(o->handle);
    for (int s = 0; s < NUM_STATUS_EFFECTS; s++) {
        status_effect &e = o->status[s];
        h.i(e.kind);
        if (e.kind == -1)
            continue;
        h.i(trem(e.timer)); h.i(e.fx); h.i(e.source); h.i(e.kind == 1 ? item_type_index(e.item) : e.spell);
        h.i(trem(e.tick_timer)); h.i(e.tick_ms); h.f(e.value);
    }
    h.i(trem(o->timer2ec));
}

// spells in flight and spell timers (the same in every character's view: once per frame)
static void hash_spells(fnv &h)
{
    for (int m = 0; m < MAX_SPELL_MISSILES; m++) {
        spell_missile &s = spell_missiles[m];
        h.i(s.handle);
        if (s.handle != -1) {
            h.fs(&s.pos.x, 3);
            h.fs((const float *)&s.orient, 9);
        }
    }
    for (int e = 0; e < MAX_SPELL_EFFECTS; e++)
        if (spell_effects[e].used)
            h.bytes(&spell_effects[e], sizeof(spell_effect));
    for (int t = 0; t < MAX_CAST_EFFECT_TRACKS; t++) {
        h.i(cast_effect_tracks[t].spell); h.i(cast_effect_tracks[t].handle); h.f(cast_effect_tracks[t].time);
    }
    for (int c = 0; c < MAX_SPELL_COOLDOWNS; c++)
        if (spell_cooldowns[c].handle != -1) {
            h.i(spell_cooldowns[c].handle); h.i(spell_cooldowns[c].spell); h.i(trem(spell_cooldowns[c].timer));
        }
    for (int g = 0; g < 108; g++)
        h.i(trem(spell_global_timers[g]));
}

static void hash_inventory(fnv &h)
{
    h.i(party_gold);
    h.i(party_inventory_count);
    for (int k = 0; k < party_inventory_count && k < 521; k++) {
        h.i(party_inventory[k].count);
        h.i(item_type_index(party_inventory[k].item));
        h.i(party_inventory[k].item ? party_inventory[k].item->charges : 0);
    }
    for (Character *o = living_list.live_next; o && o != &living_list; o = o->live_next) {
        if (o->type != 7)
            continue;
        h.i(o->handle);
        for (int s = 0; s < 10; s++) {
            h.i(item_type_index(o->equipment[s]));
            h.i(o->equipment[s] ? o->equipment[s]->charges : 0);
        }
    }
}

// the story state: the save's per-level flag / int / float blocks (with the automap bits), the conversation bits,
// the quest flags, the door bits, the level item list; and what a level script drives in the level: its script
// objects (the scripted characters' action lists), the triggers, the doors, the level objects shown or hidden
static void hash_story(fnv &h)
{
    savegame &sg = savegame_state;
    for (int l = 0; l < SAVEGAME_NUM_LEVELS; l++) {
        if (sg.visit_counts)
            h.i(sg.visit_counts[l]);
        if (sg.levels[l].data && sg.levels[l].size > 0)
            h.blob(sg.levels[l].data, (size_t)sg.levels[l].size);
        for (int s = 0; s < SAVEGAME_NUM_SLOTS; s++)
            if (sg.conversations[l][s].data && sg.conversations[l][s].size > 0)
                h.blob(sg.conversations[l][s].data, (size_t)sg.conversations[l][s].size);
    }
    const savegame_section *secs[] = { &sg.quest_flags, &sg.two_stage, &sg.level_item_hashes, &sg.map_labels };
    for (const savegame_section *s : secs)
        if (s->data && s->size > 0)
            h.blob(s->data, (size_t)s->size);
    h.i(cur_level_index);
    h.u(flece_joined); h.u(jekhar_joined); h.u(rosalind_joined); h.u(level_script_event_active);
    h.u(level_exit_block_flags); h.u(game_frozen);
}

static void hash_level(fnv &lvl)
{
    lvl.i(script_object_count);
    for (int k = 0; k < script_object_count && k < MAX_SCRIPT_OBJECTS; k++) {
        script_object &so = script_objects[k];
        if (so.end_mode == -1)
            continue;
        lvl.i(k); lvl.i(so.end_mode); lvl.i(so.num_actions); lvl.i(so.cur_action); lvl.i(so.handle);
        lvl.u(so.suspended); lvl.u(so.hidden); lvl.i(so.trigger_level); lvl.i(trem(so.timer));
    }
    for (int t = 0; t < level_trigger_count && t < MAX_LEVEL_TRIGGERS; t++)
        lvl.u(level_triggers[t].flags);
    for (int d = 0; d < num_doors; d++) {
        door_info &dr = doors[d];
        lvl.u(dr.state); lvl.i(trem(dr.timer)); lvl.f(dr.lock);
        if (dr.lobj_index >= 0 && dr.lobj_index < num_lobjs) {
            lobj &lo = lobjs[dr.lobj_index];
            lvl.fs(&lo.centre.x, 3);
            lvl.fs((const float *)&lo.orient, 9);
        }
    }
    for (int k = 0; k < num_lobjs; k++)
        lvl.u(lobjs[k].flags);
}

static void hash_camera_ext(fnv &h)
{
    camera &c = game_camera;
    h.i(c.mode); h.i(c.prev_mode); h.u(c.flags); h.u(c.num_saved_states); h.i(c.sequence != NULL);
    h.fs(&c.look_at.x, 3); h.i(c.orient_mode);
    h.f(c.yaw); h.f(c.zoom); h.f(c.elevation); h.f(c.fov); h.f(c.distance); h.f(c.look_height); h.f(c.eye_offset);
    h.f(c.eye_offset_wanted); h.f(c.saved_zoom); h.f(c.zoom_high); h.f(c.zoom_low);
    h.fs(&c.eye_pos.x, 3); h.fs((const float *)&c.eye_orient, 9); h.fs(&c.view_pos.x, 3);
    h.fs((const float *)&c.view_orient, 9); h.fs(c.height, 2); h.fs(&c.eye_velocity.x, 3);
    h.i(c.history_index); h.i(c.history_count); h.i(trem(c.auto_view_timer)); h.u(c.enemy_near);
    h.f(c.input_yaw); h.f(c.input_zoom);
}

static void hash_character(fnv &h, Character *o)
{
    h.i(o->handle);
    h.i(o->type);
    h.s(o->name);
    h.fs(&o->pos.x, 3);
    h.fs((const float *)&o->orient, 9);
    h.f(o->hp);
    h.i(o->ap);
    h.u(o->flags);
    h.i(o->layer);
    h.i(o->cur_anim);
    h.i(o->ai.mode);
    h.i(o->ai.submode);
    h.i(o->ai.target);
    h.fs(&o->ai.travel_dest.x, 3);
    h.fs(&o->velocity.x, 3);
    h.f(o->forward_speed);
    h.u(o->obj_flags);
}

static void dump_name(char *dst, size_t n, const char *src)
{
    size_t k = 0;
    for (; src && src[k] && k + 1 < n && k < 31; k++)
        dst[k] = src[k] == ' ' ? '_' : src[k];
    if (!k)
        dst[k++] = '-';
    dst[k] = 0;
}

static void dump_floats(char *dst, size_t n, const float *v, int count)
{
    size_t len = 0;
    for (int i = 0; i < count && len < n; i++)
        len += (size_t)_snprintf(dst + len, n - len, " %.9g", (double)v[i]);
}

// ---- the widened dump lines (2026-12-13) ----
// A small line builder: " key v,v,v" groups, floats as %.9g.
struct dline {
    char b[8192];
    size_t n;
    dline() : n(0) { b[0] = 0; }
    void put(const char *fmt, ...)
    {
        if (n >= sizeof b - 1)
            return;
        va_list ap;
        va_start(ap, fmt);
        int k = _vsnprintf(b + n, sizeof b - n, fmt, ap);
        va_end(ap);
        n = (k < 0 || (size_t)k >= sizeof b - n) ? sizeof b - 1 : n + (size_t)k;
        b[n] = 0;
    }
    void key(const char *k) { put(" %s ", k); }
    void ti(int v, bool comma = true)   // a timer's time left, "-" when invalid
    {
        if (v == INT_MIN)
            put(comma ? "-," : "-");
        else
            put(comma ? "%d," : "%d", v);
    }
    void fl(const float *v, int k)
    {
        for (int j = 0; j < k; j++)
            put(j + 1 < k ? "%.9g," : "%.9g", (double)v[j]);
    }
};

static void dump_ai(FILE *f, int frame, Character *o)
{
    ai_state &a = o->ai;
    living_combat &c = o->combat;
    dline d;
    d.put("D %d A %d", frame, o->handle);
    d.key("modes"); d.put("%d,%d,%d,%d,%d,%d", a.mode, a.submode, a.prev_mode, a.prev_submode, a.pending_mode, a.pending_submode);
    d.key("style"); d.put("%d", a.combat_style);
    d.key("prio"); d.put("%d", a.priority);
    d.key("aiflags"); d.put("%x", a.flags);
    d.key("targets"); d.put("%d,%d,%d,%d", a.target, a.prev_target, a.mode_target, a._unk7c);
    d.key("approach"); d.fl(&a.approach_pos.x, 3); d.put(",%d", a.approach_layer);
    d.key("range"); d.put("%.9g", (double)a.attack_range);
    d.key("cast"); d.fl(&a.cast_point.x, 3); d.put(",%d", a.cast_arg);
    d.key("misc"); d.put("%d,%.9g,%d,%d,%d", a._unk48, (double)a.wander_radius, a.emerge_move, a.disable_ms, a.cur_goal);
    d.key("path"); d.put("%d,%d,%x,", a.path_started, a.path_step, a.path_flags); d.fl(&a.path_start.x, 3);
    d.key("timers");
    const GameTimer *ts[] = { &a.timer, &a.timer30, &a.timer3c, &a.timer40, &a.timer44, &a.timer19c, &a.disable_timer,
                              &a.perception_timer, &a.timer224, &a.path_timer_a, &a.path_timer_b };
    for (int k = 0; k < 11; k++)
        d.ti(trem(*ts[k]), k < 10);
    for (int g = 0; g < 5; g++) {
        ai_goal &q = a.goals[g];
        d.put(" goal%d %d,%x,%d,%.9g,%d,", g, q.type, q.flags, q.id, (double)q.time, q.priority);
        d.fl(&q.pos.x, 3);
        d.put(",%d,%d,%d,%.9g", q.layer, q.spell, q.target, (double)q.arg);
    }
    d.key("slots");
    for (int s = 0; s < 8; s++)
        d.put(s < 7 ? "%d," : "%d", a.attack_point_users[s]);
    d.key("combat");
    d.put("%d,", c.target);
    d.ti(c.timer == -1 ? INT_MIN : c.timer - Timestamp_ticker);
    d.put("%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%.9g,%.9g,%d", c.state, c.move_variant, c.chain_learn, c.chain_count,
          c.chain_index, c.last_chain_skill, c.attack_turn, c.anim, c.chain_skill, c.skill, c.hits, c.flinch_anim,
          (double)c.pos_mod, (double)c.cooldown, c.backstab_full);
    d.key("stats"); d.put("%d,%d,%d,%.9g,%d,%d", o->level, o->xp, o->team, (double)o->base_max_hp, o->base_max_ap, o->hit_by_party);
    for (int s = 0; s < NUM_STATUS_EFFECTS; s++) {
        status_effect &e = o->status[s];
        if (e.kind == -1)
            continue;
        d.put(" status%d %d,", s, e.kind);
        d.ti(trem(e.timer));
        d.put("%d,%d,%d,", e.fx, e.source, e.kind == 1 ? item_type_index(e.item) : e.spell);
        d.ti(trem(e.tick_timer));
        d.put("%d,%.9g", e.tick_ms, (double)e.value);
    }
    d.key("aptimer"); d.ti(trem(o->timer2ec), false);
    if (o->type == 7) {
        d.key("equip");
        for (int s = 0; s < 10; s++)
            d.put(s < 9 ? "%d/%d," : "%d/%d", item_type_index(o->equipment[s]), o->equipment[s] ? o->equipment[s]->charges : 0);
    }
    fprintf(f, "%s\n", d.b);
}

static void dump_world(FILE *f, int frame)
{
    // M: spells in flight and spell timers
    {
        dline d;
        d.put("D %d M", frame);
        for (int m = 0; m < MAX_SPELL_MISSILES; m++)
            if (spell_missiles[m].handle != -1) {
                d.put(" missile%d %d,", m, spell_missiles[m].handle);
                d.fl(&spell_missiles[m].pos.x, 3);
            }
        for (int e = 0; e < MAX_SPELL_EFFECTS; e++)
            if (spell_effects[e].used) {
                d.put(" spfx%d %d", e, spell_effects[e].slot);
                for (int k = 0; k < 12; k++)
                    d.put(",%x", (unsigned)spell_effects[e].data[k]);
            }
        for (int t = 0; t < MAX_CAST_EFFECT_TRACKS; t++)
            if (cast_effect_tracks[t].spell != -1)
                d.put(" track%d %d,%d,%.9g", t, cast_effect_tracks[t].spell, cast_effect_tracks[t].handle,
                      (double)cast_effect_tracks[t].time);
        for (int c = 0; c < MAX_SPELL_COOLDOWNS; c++)
            if (spell_cooldowns[c].handle != -1) {
                d.put(" cool%d %d,%d,", c, spell_cooldowns[c].handle, spell_cooldowns[c].spell);
                d.ti(trem(spell_cooldowns[c].timer), false);
            }
        for (int g = 0; g < 108; g++)
            if (spell_global_timers[g].value != -1) {
                d.put(" gtimer%d ", g);
                d.ti(trem(spell_global_timers[g]), false);
            }
        fprintf(f, "%s\n", d.b);
    }
    // I: the party inventory and gold
    {
        dline d;
        d.put("D %d I gold %d items %d", frame, party_gold, party_inventory_count);
        for (int k = 0; k < party_inventory_count && k < 521; k++)
            d.put(" inv%d %d,%d,%d", k, party_inventory[k].count, item_type_index(party_inventory[k].item),
                  party_inventory[k].item ? party_inventory[k].item->charges : 0);
        fprintf(f, "%s\n", d.b);
    }
    // S: the story state: the current level's flag / int / float block in hex, the other blocks as hashes
    {
        savegame &sg = savegame_state;
        dline d;
        d.put("D %d S level %d joined %d,%d,%d event %d exitblock %x frozen %d", frame, cur_level_index, flece_joined,
              jekhar_joined, rosalind_joined, level_script_event_active, level_exit_block_flags, game_frozen);
        if (cur_level_index >= 0 && cur_level_index < SAVEGAME_NUM_LEVELS) {
            savegame_level_data &ld = sg.levels[cur_level_index];
            if (ld.data && ld.size > 0) {
                // the flag bits (before the automap bits), then the ints and floats after the bit area
                unsigned nfb = (ld.num_flags + 7) / 8;
                d.put(" curflags ");
                for (unsigned k = 0; k < nfb && k < 256; k++)
                    d.put("%02x", ld.data[k]);
                size_t vars = (ld.num_flags + ld.num_bits + 7) / 8;
                const int *iv = (const int *)(ld.data + vars);
                d.put(" curints");
                for (int k = 0; k < ld.num_ints && k < 64; k++)
                    d.put(k ? ",%d" : " %d", iv[k]);
                if (!ld.num_ints)
                    d.put(" -");
                const float *fv = (const float *)(iv + ld.num_ints);
                d.put(" curfloats");
                for (int k = 0; k < ld.num_floats && k < 64; k++)
                    d.put(k ? ",%.9g" : " %.9g", (double)fv[k]);
                if (!ld.num_floats)
                    d.put(" -");
            }
        }
        for (int l = 0; l < SAVEGAME_NUM_LEVELS; l++) {
            fnv h;
            if (sg.levels[l].data && sg.levels[l].size > 0)
                h.blob(sg.levels[l].data, (size_t)sg.levels[l].size);
            for (int s = 0; s < SAVEGAME_NUM_SLOTS; s++)
                if (sg.conversations[l][s].data && sg.conversations[l][s].size > 0)
                    h.blob(sg.conversations[l][s].data, (size_t)sg.conversations[l][s].size);
            d.put(" lvl%d %d,%08x", l, sg.visit_counts ? sg.visit_counts[l] : 0, (unsigned)h.h);
        }
        if (sg.quest_flags.data && sg.quest_flags.size > 0) {
            d.put(" quests ");
            for (int k = 0; k < sg.quest_flags.size && k < 64; k++)
                d.put("%02x", sg.quest_flags.data[k]);
        }
        fnv h2;
        if (sg.two_stage.data && sg.two_stage.size > 0)
            h2.blob(sg.two_stage.data, (size_t)sg.two_stage.size);
        d.put(" twostage %016llx", h2.h);
        fprintf(f, "%s\n", d.b);
    }
    // P: the level's script objects; V: its doors, triggers and shown level objects
    for (int k = 0; k < script_object_count && k < MAX_SCRIPT_OBJECTS; k++) {
        script_object &so = script_objects[k];
        if (so.end_mode == -1)
            continue;
        dline d;
        d.put("D %d P %d handle %d endmode %d action %d,%d susp %d hidden %d trig %d,", frame, k, so.handle, so.end_mode,
              so.cur_action, so.num_actions, so.suspended, so.hidden, so.trigger_level);
        d.ti(trem(so.timer), false);
        fprintf(f, "%s\n", d.b);
    }
    {
        dline d;
        d.put("D %d V triggers", frame);
        for (int t = 0; t < level_trigger_count && t < MAX_LEVEL_TRIGGERS; t++)
            d.put(t ? ",%x" : " %x", level_triggers[t].flags);
        if (!level_trigger_count)
            d.put(" -");
        for (int k = 0; k < num_doors; k++) {
            door_info &dr = doors[k];
            d.put(" door%d %x,", k, dr.state);
            d.ti(trem(dr.timer));
            d.put("%.9g", (double)dr.lock);
            if (dr.lobj_index >= 0 && dr.lobj_index < num_lobjs) {
                d.put(",");
                d.fl((const float *)&lobjs[dr.lobj_index].orient, 9);
            }
        }
        fnv lh;
        for (int k = 0; k < num_lobjs; k++)
            lh.u(lobjs[k].flags);
        d.put(" lobjflags %016llx", lh.h);
        fprintf(f, "%s\n", d.b);
    }
    // C: the camera's own state
    {
        camera &c = game_camera;
        dline d;
        d.put("D %d C mode %d,%d flags %x states %u seq %d orientmode %d", frame, c.mode, c.prev_mode, c.flags,
              c.num_saved_states, c.sequence != NULL, c.orient_mode);
        d.key("view"); d.put("%.9g,%.9g,%.9g,%.9g,%.9g,%.9g,%.9g,%.9g,%.9g,%.9g,%.9g", (double)c.yaw, (double)c.zoom,
                             (double)c.elevation, (double)c.fov, (double)c.distance, (double)c.look_height,
                             (double)c.eye_offset, (double)c.eye_offset_wanted, (double)c.saved_zoom,
                             (double)c.zoom_high, (double)c.zoom_low);
        d.key("lookat"); d.fl(&c.look_at.x, 3);
        d.key("eye"); d.fl(&c.eye_pos.x, 3);
        d.key("eyeorient"); d.fl((const float *)&c.eye_orient, 9);
        d.key("viewpos"); d.fl(&c.view_pos.x, 3);
        d.key("vieworient"); d.fl((const float *)&c.view_orient, 9);
        d.key("height"); d.fl(c.height, 2);
        d.key("eyevel"); d.fl(&c.eye_velocity.x, 3);
        d.key("history"); d.put("%d,%d", c.history_index, c.history_count);
        d.key("autoview"); d.ti(trem(c.auto_view_timer)); d.put("%d", c.enemy_near);
        d.key("input"); d.put("%.9g,%.9g", (double)c.input_yaw, (double)c.input_zoom);
        fprintf(f, "%s\n", d.b);
    }
}

// ---- [Debug] StateTraceScripts=1 (2026-12-15, round 5's script pilot, src/rust/notes/scripts-check.md) ----
// The level scripts' own state, off by default (with the key off not one byte of the trace changes):
//   F line: three more hashes at its end, " w <script variables> q <cutscene> e <triggers and events>". They are not
//           part of "h", so a trace with the key on, its new columns and lines removed, is the trace with it off.
//   w: the 39 level script units' file-scope globals (their .bss and worldmap's .data, the table below; timers as the time
//      left, level object pointers and sound handles as set / not set).
//   q: the cutscene "queue": the playing cutscene.tbl entry and its shot, fade and vis set, the pending escape
//      cutscene, the saved actors, the cutscene script (its name, clock, objects and their actions), whether the
//      level's frame hook is parked (script_play_cutscene) and a continuation is waiting.
//   e: the level triggers (flags, and whether cur_character is inside a radius trigger or crossed a line trigger in
//      this frame, by the trace's own test), the level exit (trigger, index, return point, block flags), the level
//      hooks (frame hook: the level's / parked / none), the music and its restart timer, game_frozen, the restart
//      flag, the containers' used bits, the avoid splines of the scripts, the conversation's state and speaker, every
//      script object's action list (types and arguments: the "go" flags), and the names the level's use and action
//      hooks were called with in the frame (the two hook pointers are wrapped while the key is on).
//   "T <frame> ..." line: what changed in the frame (only when something did): use:NAME and action:NAME (the hook
//      calls), trip:I / tflags:I:OLD>NEW / in:I / out:I / cross:I (triggers), exit:I, var:NAME:OLD>NEW (a unit
//      global), flag:L.I:0>1, int:L.I:OLD>NEW, float:L.I:OLD>NEW (the save's script variables of any level),
//      so:K:OLD>NEW and cso:K:OLD>NEW (the action a script object / cutscene script object started; "->N" its
//      first, "N>-" its end), cs:NAME, shot:N, cscript:NAME, pending:NAME,
//      hook:OLD>NEW, conv:OLD>NEW, level:OLD>NEW.
//   "N <level> f h,h,.. i h,.. d h,.." lines (after each epoch's first frame): the name hashes (name_hash_nocase) of
//      each level's flags, ints and floats in save order, so tools/trace-diff.mjs can name them.
//   dumps (on the dump frames): D W <unit> (the unit's globals, name=value), D Q (cutscene), D E (triggers and
//      events), D Y <level> (that level's set flags, ints and floats), D J <k> / D Z <k> (a script object's / a
//      cutscene script object's actions). key=value tokens throughout.
// Not reachable from here: the four function-local static timers (ls_eleh_cutscene_timer 0x257e9e8,
// ls_lpalaceint_sneak_frame_timer 0x257ea08, ls_wolongcaverns_demilich_timer 0x257ea7c, ls_ionaext_elevator_timer
// 0x257eb00): they have no name outside their function. Their effects reach the hashes above.
static int trace_scripts;
#endif // RUST_HARNESS_RETIRED

// The level script units' globals (game/level_script_*.cpp; addresses in their files and symbols/sum.symbols).

extern bool ls_catacombs_carados_cutscene_done, ls_catacombs_boss_dead_done;
extern int ls_catacombs_ball1_fx, ls_catacombs_ball2_fx;
extern lobj *ls_catacombs_ball1_lobj, *ls_catacombs_ball2_lobj;
extern bool ls_eleh_go_top, ls_eleh_go_ground, ls_eleh_go_bottom, ls_eleh_join_joseph;
extern int ls_eleh_cutscene_state;
extern bool ls_ikaemosbottomint2_trapped_titus_done, ls_ikaemosbottomint2_titus_intro_done;
extern GameTimer ls_ikaemosbottomint2_timer;
extern bool ls_ikaemostopint_found_boss_done, ls_ikaemostopint_boss_killed_done, ls_ikaemostopint_joseph_spoke;
extern GameTimer ls_ionaext02_timer;
extern bool ls_ionaext02_trapped_luminar_done, ls_ionaext02_luminar_intro_done;
extern int ls_ionaext_cutscene_state;
extern bool ls_ionaext_go_up, ls_ionaext_go_down, ls_ionaext_go_home;
extern bool ls_jadetemple_murod_intro_done, ls_jadetemple_tiger_dead_done, ls_jadetemple_murod_dead_done,
    ls_jadetemple_tg_intro_done, ls_jadetemple_place_pending;
extern GameTimer ls_jadetemple_fade_timer, ls_jadetemple_tiger2_timer;
extern bool ls_khosanilab_ring_of_fire_done, ls_khosanilab_salstart_done;
extern int ls_khosanilab_puzzle_grid[8][5];
extern GameTimer ls_khosanilab_timer;
extern int ls_khosanilab_path_len;
extern avoid_spline_def ls_khosanilab_path;
extern int ls_khosanilab_path_splines[10];
extern int ls_khosanilab_path_spline_count;
extern bool ls_khosanilab_flippers[10][7];
extern bool ls_khosanilab2_pyrulstart_done, ls_khosanilab2_trapped_pyrul_done;
extern GameTimer ls_lenele3d_timer;
extern int ls_lenele3d_unused_9dc;
extern bool ls_liangshan_phoenix_serpent_done, ls_liangshan_phoenix_dead_done;
extern GameTimer ls_lpalaceint_sneak_timer;
extern bool ls_lpalaceint_caught_counts, ls_lpalaceint_got_suit_done, ls_lpalaceint_yago_meeting_pending,
    ls_lpalaceint_caught_remark_pending, ls_lpalaceint_king_audience_pending, ls_lpalaceint_talked_to_joe;
extern int ls_lpalaceint_sneak_state, ls_lpalaceint_remark_stage;
extern bool ls_lpalaceint02_sgintro_done, ls_lpalaceint02_bothdead_done;
extern bool ls_masad_barb_done, ls_masad_barb_music_done;
extern bool ls_rand_forest01_serpent_intro_done, ls_rand_forest01_serpent_killed_done, ls_rand_forest01_exit_pending;
extern bool ls_rand_forestnite1_ghost_intro_done, ls_rand_forestnite1_ghost_killed_done;
extern bool ls_rand_hills01_phoenix_intro_done, ls_rand_hills01_phoenix_killed_done, ls_rand_hills01_found_khosani;
extern bool ls_sewerboss_golems_done;
extern GameTimer ls_sewerboss_music_timer;
extern int ls_sewerboss_avoid_spline, ls_sewer_arrival;
extern bool ls_templeint_tiger_intro_done, ls_templeint_tiger_killed_done, ls_templeint_play_urathmyth1a,
    ls_templeint_play_urathmyth1b, ls_templeint_play_urathmyth1c, ls_templeint_play_urathmyth1d,
    ls_templeint_play_urathmyth2a, ls_templeint_play_urathmyth2b, ls_templeint_play_urathmyth2c,
    ls_templeint_play_urathmyth2d, ls_templeint_eavesdrop_pending;
extern bool ls_templeint2_mach_killed_done, ls_templeint2_unused_9b5, ls_templeint2_forge_entered,
    ls_templeint2_act4_played, ls_templeint2_end2_ready;
extern bool ls_test_saved_max_skills, ls_test_saved_all_summons;
extern bool ls_wolong_place_pending;
extern bool ls_wolong2_alert_pending;
extern GameTimer ls_wolongcaverns_trap1_timer, ls_wolongcaverns_trap2_timer, ls_wolongcaverns_ptrap_timer;
extern vector3 ls_wolongcaverns_ptrap_pos, ls_wolongcaverns_spike_pos[6];
extern int ls_wolongcaverns_poisonmist_sound, ls_wolongcaverns_speartrap_sound, ls_wolongcaverns_ptrap_fx,
    ls_wolongcaverns_trap2_fx, ls_wolongcaverns_trap1_fx, ls_wolongcaverns_demilich_step,
    ls_wolongcaverns_demilich_state;
extern int ls_worldmap1_num_encounter_levels;
extern bool Random_encounters_enabled;
extern navpoint ls_worldmap1_start;
extern GameTimer ls_worldmap1_encounter_timer;

enum { SV_B, SV_I, SV_F, SV_T, SV_P, SV_S, SV_RAW };   // bool, int, float, timer, pointer, sound handle, bytes
struct script_var {
    const char *unit;
    const char *name;
    const void *p;
    int kind;
    int size;
};
#define SV(unit, v, kind) { unit, #v, (const void *)&(v), kind, (int)sizeof(v) }
static const script_var script_vars[] = {
    SV("catacombs", ls_catacombs_carados_cutscene_done, SV_B), SV("catacombs", ls_catacombs_ball1_fx, SV_I),
    SV("catacombs", ls_catacombs_ball2_fx, SV_I), SV("catacombs", ls_catacombs_boss_dead_done, SV_B),
    SV("catacombs", ls_catacombs_ball1_lobj, SV_P), SV("catacombs", ls_catacombs_ball2_lobj, SV_P),
    SV("eleh", ls_eleh_go_top, SV_B), SV("eleh", ls_eleh_go_ground, SV_B), SV("eleh", ls_eleh_go_bottom, SV_B),
    SV("eleh", ls_eleh_join_joseph, SV_B), SV("eleh", ls_eleh_cutscene_state, SV_I),
    SV("ikaemosl2", ls_ikaemosbottomint2_trapped_titus_done, SV_B), SV("ikaemosl2", ls_ikaemosbottomint2_timer, SV_T),
    SV("ikaemosl2", ls_ikaemosbottomint2_titus_intro_done, SV_B),
    SV("ikaemosu", ls_ikaemostopint_found_boss_done, SV_B), SV("ikaemosu", ls_ikaemostopint_boss_killed_done, SV_B),
    SV("ikaemosu", ls_ikaemostopint_joseph_spoke, SV_B),
    SV("iona_ext2", ls_ionaext02_timer, SV_T), SV("iona_ext2", ls_ionaext02_trapped_luminar_done, SV_B),
    SV("iona_ext2", ls_ionaext02_luminar_intro_done, SV_B),
    SV("ionaext", ls_ionaext_cutscene_state, SV_I), SV("ionaext", ls_ionaext_go_up, SV_B),
    SV("ionaext", ls_ionaext_go_down, SV_B), SV("ionaext", ls_ionaext_go_home, SV_B),
    SV("jadetemple", ls_jadetemple_murod_intro_done, SV_B), SV("jadetemple", ls_jadetemple_tiger_dead_done, SV_B),
    SV("jadetemple", ls_jadetemple_tiger2_timer, SV_T), SV("jadetemple", ls_jadetemple_murod_dead_done, SV_B),
    SV("jadetemple", ls_jadetemple_tg_intro_done, SV_B), SV("jadetemple", ls_jadetemple_fade_timer, SV_T),
    SV("jadetemple", ls_jadetemple_place_pending, SV_B),
    SV("khosani_lab", ls_khosanilab_ring_of_fire_done, SV_B), SV("khosani_lab", ls_khosanilab_puzzle_grid, SV_I),
    SV("khosani_lab", ls_khosanilab_timer, SV_T), SV("khosani_lab", ls_khosanilab_path_len, SV_I),
    SV("khosani_lab", ls_khosanilab_path, SV_RAW), SV("khosani_lab", ls_khosanilab_path_splines, SV_I),
    SV("khosani_lab", ls_khosanilab_path_spline_count, SV_I), SV("khosani_lab", ls_khosanilab_salstart_done, SV_B),
    SV("khosani_lab", ls_khosanilab_flippers, SV_B),
    SV("khosanilab2", ls_khosanilab2_pyrulstart_done, SV_B), SV("khosanilab2", ls_khosanilab2_trapped_pyrul_done, SV_B),
    SV("lenele3d", ls_lenele3d_timer, SV_T), SV("lenele3d", ls_lenele3d_unused_9dc, SV_I),
    SV("liangshan", ls_liangshan_phoenix_serpent_done, SV_B), SV("liangshan", ls_liangshan_phoenix_dead_done, SV_B),
    SV("lpalaceint", ls_lpalaceint_sneak_timer, SV_T), SV("lpalaceint", ls_lpalaceint_caught_counts, SV_B),
    SV("lpalaceint", ls_lpalaceint_got_suit_done, SV_B), SV("lpalaceint", ls_lpalaceint_sneak_state, SV_I),
    SV("lpalaceint", ls_lpalaceint_yago_meeting_pending, SV_B), SV("lpalaceint", ls_lpalaceint_remark_stage, SV_I),
    SV("lpalaceint", ls_lpalaceint_caught_remark_pending, SV_B),
    SV("lpalaceint", ls_lpalaceint_king_audience_pending, SV_B), SV("lpalaceint", ls_lpalaceint_talked_to_joe, SV_B),
    SV("lpalaceint02", ls_lpalaceint02_sgintro_done, SV_B), SV("lpalaceint02", ls_lpalaceint02_bothdead_done, SV_B),
    SV("masad", ls_masad_barb_done, SV_B), SV("masad", ls_masad_barb_music_done, SV_B),
    SV("rand_forest01", ls_rand_forest01_serpent_intro_done, SV_B),
    SV("rand_forest01", ls_rand_forest01_serpent_killed_done, SV_B),
    SV("rand_forest01", ls_rand_forest01_exit_pending, SV_B),
    SV("rand_forestnite1", ls_rand_forestnite1_ghost_intro_done, SV_B),
    SV("rand_forestnite1", ls_rand_forestnite1_ghost_killed_done, SV_B),
    SV("rand_hills01", ls_rand_hills01_phoenix_intro_done, SV_B),
    SV("rand_hills01", ls_rand_hills01_phoenix_killed_done, SV_B), SV("rand_hills01", ls_rand_hills01_found_khosani, SV_B),
    SV("sewers", ls_sewerboss_golems_done, SV_B), SV("sewers", ls_sewerboss_music_timer, SV_T),
    SV("sewers", ls_sewerboss_avoid_spline, SV_I), SV("sewers", ls_sewer_arrival, SV_I),
    SV("temple_inside", ls_templeint_tiger_intro_done, SV_B), SV("temple_inside", ls_templeint_tiger_killed_done, SV_B),
    SV("temple_inside", ls_templeint_play_urathmyth1a, SV_B), SV("temple_inside", ls_templeint_play_urathmyth1b, SV_B),
    SV("temple_inside", ls_templeint_play_urathmyth1c, SV_B), SV("temple_inside", ls_templeint_play_urathmyth1d, SV_B),
    SV("temple_inside", ls_templeint_play_urathmyth2a, SV_B), SV("temple_inside", ls_templeint_play_urathmyth2b, SV_B),
    SV("temple_inside", ls_templeint_play_urathmyth2c, SV_B), SV("temple_inside", ls_templeint_play_urathmyth2d, SV_B),
    SV("temple_inside", ls_templeint_eavesdrop_pending, SV_B),
    SV("templeint2", ls_templeint2_mach_killed_done, SV_B), SV("templeint2", ls_templeint2_unused_9b5, SV_B),
    SV("templeint2", ls_templeint2_forge_entered, SV_B), SV("templeint2", ls_templeint2_act4_played, SV_B),
    SV("templeint2", ls_templeint2_end2_ready, SV_B),
    SV("test", ls_test_saved_max_skills, SV_B), SV("test", ls_test_saved_all_summons, SV_B),
    SV("wolong", ls_wolong_place_pending, SV_B), SV("wolong2", ls_wolong2_alert_pending, SV_B),
    SV("wolong_caverns", ls_wolongcaverns_trap1_timer, SV_T), SV("wolong_caverns", ls_wolongcaverns_trap2_timer, SV_T),
    SV("wolong_caverns", ls_wolongcaverns_ptrap_timer, SV_T), SV("wolong_caverns", ls_wolongcaverns_ptrap_pos, SV_F),
    SV("wolong_caverns", ls_wolongcaverns_spike_pos, SV_F),
    SV("wolong_caverns", ls_wolongcaverns_poisonmist_sound, SV_S),
    SV("wolong_caverns", ls_wolongcaverns_speartrap_sound, SV_S), SV("wolong_caverns", ls_wolongcaverns_ptrap_fx, SV_I),
    SV("wolong_caverns", ls_wolongcaverns_trap2_fx, SV_I), SV("wolong_caverns", ls_wolongcaverns_trap1_fx, SV_I),
    SV("wolong_caverns", ls_wolongcaverns_demilich_step, SV_I),
    SV("wolong_caverns", ls_wolongcaverns_demilich_state, SV_I),
    SV("worldmap", ls_worldmap1_num_encounter_levels, SV_I), SV("worldmap", Random_encounters_enabled, SV_B),
    SV("worldmap", ls_worldmap1_start, SV_RAW), SV("worldmap", ls_worldmap1_encounter_timer, SV_T),
};
#undef SV
#define NUM_SCRIPT_VARS (int)(sizeof script_vars / sizeof script_vars[0])
#ifdef RUST_HARNESS
// The same table for the Rust trace (harness_script_var has script_var's layout).
static_assert(sizeof(script_var) == 32 && offsetof(script_var, kind) == 24, "harness_script_var layout");
extern "C" const script_var *const rs_harness_script_vars_p = script_vars;
extern "C" const int rs_harness_script_var_count = NUM_SCRIPT_VARS;
#endif
#ifndef RUST_HARNESS_RETIRED

// A variable's comparable bytes: pointers and sound handles reduced to set / not set (heap addresses and the sound
// system's handles differ between runs); timers raw (they change only when the script sets them).
static int sv_canon(const script_var &v, unsigned char *out)
{
    if (v.kind == SV_P) {
        out[0] = *(void *const *)v.p != NULL;
        return 1;
    }
    if (v.kind == SV_S) {
        out[0] = *(const int *)v.p != -1;
        return 1;
    }
    memcpy(out, v.p, (size_t)v.size);
    return v.size;
}

// A variable's value as text, from its comparable bytes: bools as a 0/1 string, ints and floats comma lists, timers as
// the time left ("-" invalid), bytes as a hash.
static void sv_format(dline &d, const script_var &v, const unsigned char *b)
{
    switch (v.kind) {
    case SV_B:
        for (int k = 0; k < v.size; k++)
            d.put("%d", b[k] ? 1 : 0);
        break;
    case SV_I:
        for (int k = 0; k < v.size / 4; k++) {
            int x;
            memcpy(&x, b + 4 * k, 4);
            d.put(k ? ",%d" : "%d", x);
        }
        break;
    case SV_F:
        for (int k = 0; k < v.size / 4; k++) {
            float x;
            memcpy(&x, b + 4 * k, 4);
            d.put(k ? ",%.9g" : "%.9g", (double)x);
        }
        break;
    case SV_T:
        for (int k = 0; k < v.size / (int)sizeof(GameTimer); k++) {
            GameTimer t;
            memcpy(&t, b + k * sizeof(GameTimer), sizeof(GameTimer));
            if (k)
                d.put(",");
            d.ti(trem(t), false);
        }
        break;
    case SV_P:
    case SV_S:
        d.put("%d", b[0]);
        break;
    default: {
        fnv h;
        h.bytes(b, (size_t)v.size);
        d.put("%016llx", h.h);
    }
    }
}

static void sv_hash(fnv &h, const script_var &v)
{
    unsigned char b[512];
    int n = sv_canon(v, b);
    if (v.kind == SV_T) {
        for (int k = 0; k < v.size / (int)sizeof(GameTimer); k++)
            h.i(trem(((const GameTimer *)v.p)[k]));
    } else
        h.bytes(b, (size_t)n);
}

// The level's use and action hooks, wrapped while the key is on: the names they are called with in a frame.
#define SCRIPT_CALL_LOG 32
static char script_call_log[SCRIPT_CALL_LOG][40];
static int script_call_n;
#ifdef RUST_HARNESS
// RustHarness=2: the Rust trace reads this log (the hooks are wrapped once, by this side).
extern "C" char (*const harness_script_call_log)[40] = script_call_log;
extern "C" int *const harness_script_call_n = &script_call_n;
#endif
static char (*script_real_use)(const char *name);
static void (*script_real_action)(dialogue_action *action);
static void script_log_call(const char *kind, const char *name)
{
    if (script_call_n < SCRIPT_CALL_LOG) {
        char nm[32];
        dump_name(nm, sizeof nm, name);
        _snprintf(script_call_log[script_call_n], sizeof script_call_log[0], "%s:%s", kind, nm);
        script_call_log[script_call_n][sizeof script_call_log[0] - 1] = 0;
    }
    script_call_n++;
}
static char script_trace_use(const char *name)
{
    script_log_call("use", name);
    return script_real_use ? script_real_use(name) : 0;
}
static void script_trace_action(dialogue_action *action)
{
    script_log_call("action", action ? action->name : NULL);
    if (script_real_action)
        script_real_action(action);
}
static void script_wrap_hooks()
{
    if (level_script_use_fn && level_script_use_fn != script_trace_use) {
        script_real_use = level_script_use_fn;
        level_script_use_fn = script_trace_use;
    }
    if (level_script_action_fn && level_script_action_fn != script_trace_action) {
        script_real_action = level_script_action_fn;
        level_script_action_fn = script_trace_action;
    }
}

// The frame hook: 0 none, 1 the level's own, 2 parked by a cutscene (script_cutscene_done), 3 other.
static int script_hook_code()
{
    if (!level_script_frame_fn)
        return 0;
    if (cur_level_index >= 0 && cur_level_index < NUM_LEVEL_SCRIPTS
        && level_script_frame_fn == level_script_table[cur_level_index].frame)
        return 1;
    return level_script_frame_fn == script_cutscene_done ? 2 : 3;
}

static int cutscene_entry_index(const cutscene_entry *e)
{
    return e && e >= cutscene_entries && e < cutscene_entries + MAX_CUTSCENES ? (int)(e - cutscene_entries) : (e ? -2 : -1);
}
static int cutscene_name_index(const char *name)
{
    if (!name)
        return -1;
    for (int k = 0; k < cutscene_num_entries && k < MAX_CUTSCENES; k++)
        if (cutscene_entries[k].name == name)
            return k;
    return -2;
}
static const char *cutscene_entry_name(int k)
{
    return k >= 0 && k < MAX_CUTSCENES && cutscene_entries[k].name ? cutscene_entries[k].name : "-";
}

// Trigger status by the trace's own test (not the game's, so that it calls no game code): 1 when cur_character is
// within a radius trigger's radius, or its step of this frame (last_pos to pos, lengthened by 0.3 at both ends as
// level_check_triggers does) crosses a line trigger's two points in x / z.
static int trigger_status(const level_trigger &t)
{
    Character *c = cur_character;
    if (!c)
        return 0;
    if (t.type == 1) {
        if (!t.nav)
            return 0;
        float dx = t.nav->pos.x - c->pos.x, dy = t.nav->pos.y - c->pos.y, dz = t.nav->pos.z - c->pos.z;
        return dx * dx + dy * dy + dz * dz <= t.radius * t.radius;
    }
    if (t.type == 0) {
        if (!t.path || !t.path->points || t.path->count < 2)
            return 0;
        float px = c->last_pos.x, pz = c->last_pos.z, qx = c->pos.x, qz = c->pos.z;
        float dx = qx - px, dz = qz - pz, len = dx * dx + dz * dz;
        if (len <= 0)
            return 0;
        // (the game normalises the 3D step; here x / z only: a test of its own)
        float s = 0.3f / sqrtf(len);
        px -= dx * s; pz -= dz * s; qx += dx * s; qz += dz * s;
        const vector3 &a = t.path->points[0], &b = t.path->points[1];
        float d1 = (b.x - a.x) * (pz - a.z) - (b.z - a.z) * (px - a.x);
        float d2 = (b.x - a.x) * (qz - a.z) - (b.z - a.z) * (qx - a.x);
        float d3 = (qx - px) * (a.z - pz) - (qz - pz) * (a.x - px);
        float d4 = (qx - px) * (b.z - pz) - (qz - pz) * (b.x - px);
        return ((d1 < 0) != (d2 < 0)) && ((d3 < 0) != (d4 < 0));
    }
    return 0;
}

static unsigned hash_str(const char *s)
{
    fnv h;
    if (s)
        h.s(s);
    return (unsigned)h.h;
}

static void hash_script_object_actions(fnv &h, const script_object &so)
{
    h.i(so.num_actions);
    for (int a = 0; a < so.num_actions && a < 54; a++) {
        h.i(so.actions[a].type); h.i(so.actions[a].arg0c); h.i(so.actions[a].arg10); h.u(so.actions[a].flag14);
    }
    h.i(so.path != NULL);
    h.s(so.trigger);
}

static void hash_scripts_w(fnv &w)
{
    for (int k = 0; k < NUM_SCRIPT_VARS; k++)
        sv_hash(w, script_vars[k]);
}

static void hash_scripts_q(fnv &q)
{
    cutscene &cs = the_cutscene;
    q.i(cutscene_entry_index(cs.data)); q.i(cs.num_sequences); q.i(cs.cur_sequence); q.i(cs.cur_fade_event);
    q.u(cs.sequence_started); q.f(cs.time_offset); q.f(cs.end_time); q.i(cs.vis_index); q.f(cutscene_last_time);
    for (int k = 0; k < MAX_CUTSCENE_SHOT_EFFECTS; k++)
        q.i(cs.fx_handles[k]);
    q.i(cutscene_name_index(cutscene_pending_name));
    q.i(cutscene_num_saved_actors);
    for (int k = 0; k < cutscene_num_saved_actors && k < MAX_CUTSCENE_SAVED_ACTORS; k++) {
        const cutscene_saved_actor &a = cutscene_saved_actors[k];
        q.i(a.name_hash); q.u(a.summonlike); q.u(a.flag_20); q.u(a.alt_texture); q.u(a.active);
    }
    q.s(cutscene_script_name); q.f(cutscene_time); q.i(cutscene_script_object_count); q.i(cutscene_navpoint_count);
    for (int k = 0; k < cutscene_script_object_count && k < MAX_CUTSCENE_SCRIPT_OBJECTS; k++) {
        const script_object &so = cutscene_script_objects[k];
        q.i(so.end_mode);
        if (so.end_mode == -1)
            continue;
        q.i(so.cur_action); q.i(so.handle); q.u(so.suspended); q.u(so.hidden); q.i(trem(so.timer));
        hash_script_object_actions(q, so);
    }
    q.i(script_hook_code()); q.i(cutscene_done_callback != NULL); q.i(cutscene_saved_frame_fn != NULL);
    q.u(game_flags & GF_CUTSCENE);
}

static void hash_scripts_e(fnv &e)
{
    for (int t = 0; t < level_trigger_count && t < MAX_LEVEL_TRIGGERS; t++) {
        e.u(level_triggers[t].flags); e.i(trigger_status(level_triggers[t]));
    }
    int xi = -1;
    for (int t = 0; t < level_trigger_count && t < MAX_LEVEL_TRIGGERS; t++)
        if (level_exit_trigger == level_triggers[t].name)
            xi = t;
    e.i(level_exit_trigger ? xi : -1); e.i(level_exit_trigger_index); e.u(hash_str(level_pending_exit_name));
    e.fs(&level_exit_return_pos.x, 3); e.u(level_exit_block_flags);
    e.u(game_frozen); e.u(level_script_restarting); e.u(No_cutscenes); e.u(Do_frame_callback);
    e.i(level_music); e.i(trem(level_music_stop_timer));
    e.i(lc_entry_count);
    for (int k = 0; k < lc_entry_count && k < 50; k++)
        e.u(lc_entries[k].flags);
    for (int k = 0; k < MAX_SCRIPT_AVOID_SPLINES; k++) {
        e.i(script_avoid_splines[k].key); e.i(script_avoid_splines[k].spline);
    }
    e.i(conversation_active.state); e.i(conversation_active.speaker ? conversation_active.speaker->handle : -1);
    for (int k = 0; k < script_object_count && k < MAX_SCRIPT_OBJECTS; k++)
        if (script_objects[k].end_mode != -1)
            hash_script_object_actions(e, script_objects[k]);
    e.i(script_call_n);
    for (int k = 0; k < script_call_n && k < SCRIPT_CALL_LOG; k++)
        e.s(script_call_log[k]);
}

// ---- the per-frame events: a snapshot of the last frame ----
static bool snap_valid;
static unsigned char snap_vars[4096];
static int snap_var_off[NUM_SCRIPT_VARS + 1];
static unsigned snap_trig_flags[MAX_LEVEL_TRIGGERS];
static int snap_trig_status[MAX_LEVEL_TRIGGERS], snap_trig_count;
static const char *snap_exit;
static int snap_cs, snap_shot, snap_pending, snap_hook, snap_conv, snap_level;
static char snap_cscript[0x24];
static int snap_so[MAX_SCRIPT_OBJECTS], snap_cso[MAX_CUTSCENE_SCRIPT_OBJECTS];
static ubyte *snap_lvl[SAVEGAME_NUM_LEVELS];
static int snap_lvl_size[SAVEGAME_NUM_LEVELS];

static void ev_level_data(dline &d, int l)
{
    savegame_level_data &ld = savegame_state.levels[l];
    int size = ld.data && ld.size > 0 ? ld.size : 0;
    if (size != snap_lvl_size[l]) {
        if (snap_valid && (size || snap_lvl_size[l]))
            d.put(" lvlsize:%d:%d>%d", l, snap_lvl_size[l], size);
        free(snap_lvl[l]);
        snap_lvl[l] = size ? (ubyte *)malloc((size_t)size) : NULL;
        snap_lvl_size[l] = size;
        if (snap_lvl[l])
            memcpy(snap_lvl[l], ld.data, (size_t)size);
        return;
    }
    if (!size || !memcmp(snap_lvl[l], ld.data, (size_t)size))
        return;
    if (snap_valid) {
        unsigned nf = ld.num_flags;
        for (unsigned k = 0; k < nf && (k >> 3) < (unsigned)size; k++) {
            int o = (snap_lvl[l][k >> 3] >> (k & 7)) & 1, n = (ld.data[k >> 3] >> (k & 7)) & 1;
            if (o != n)
                d.put(" flag:%d.%u:%d>%d", l, k, o, n);
        }
        size_t vars = (ld.num_flags + ld.num_bits + 7) / 8;
        for (int k = 0; k < ld.num_ints && vars + 4 * (size_t)(k + 1) <= (size_t)size; k++) {
            int o, n;
            memcpy(&o, snap_lvl[l] + vars + 4 * k, 4);
            memcpy(&n, ld.data + vars + 4 * k, 4);
            if (o != n)
                d.put(" int:%d.%d:%d>%d", l, k, o, n);
        }
        size_t fo = vars + 4 * (size_t)ld.num_ints;
        for (int k = 0; k < ld.num_floats && fo + 4 * (size_t)(k + 1) <= (size_t)size; k++) {
            float o, n;
            memcpy(&o, snap_lvl[l] + fo + 4 * k, 4);
            memcpy(&n, ld.data + fo + 4 * k, 4);
            if (memcmp(&o, &n, 4))
                d.put(" float:%d.%d:%.9g>%.9g", l, k, (double)o, (double)n);
        }
        // the automap bits (between the flags and the ints) only as a count
        unsigned changed = 0;
        for (unsigned k = nf; k < nf + ld.num_bits && (k >> 3) < (unsigned)size; k++)
            changed += ((snap_lvl[l][k >> 3] ^ ld.data[k >> 3]) >> (k & 7)) & 1;
        if (changed)
            d.put(" automap:%d:%u", l, changed);
    }
    memcpy(snap_lvl[l], ld.data, (size_t)size);
}

static void script_events(FILE *f, int frame)
{
    dline d;
    d.put("T %d", frame);
    size_t start = d.n;
    for (int k = 0; k < script_call_n && k < SCRIPT_CALL_LOG; k++)
        d.put(" %s", script_call_log[k]);
    if (script_call_n > SCRIPT_CALL_LOG)
        d.put(" calls:%d", script_call_n);
    if (snap_valid && cur_level_index != snap_level)
        d.put(" level:%d>%d", snap_level, cur_level_index);
    // the unit globals
    int off = 0;
    for (int k = 0; k < NUM_SCRIPT_VARS; k++) {
        unsigned char b[512];
        int n = sv_canon(script_vars[k], b);
        if (snap_valid && memcmp(snap_vars + off, b, (size_t)n)) {
            d.put(" var:%s:", script_vars[k].name);
            sv_format(d, script_vars[k], snap_vars + off);
            d.put(">");
            sv_format(d, script_vars[k], b);
        }
        memcpy(snap_vars + off, b, (size_t)n);
        off += n;
    }
    // the triggers (a new level's table is not a change)
    bool same_table = snap_valid && cur_level_index == snap_level && level_trigger_count == snap_trig_count;
    for (int t = 0; t < level_trigger_count && t < MAX_LEVEL_TRIGGERS; t++) {
        unsigned fl = level_triggers[t].flags;
        int st = trigger_status(level_triggers[t]);
        if (same_table) {
            if ((fl & LEVEL_TRIGGER_TRIPPED) && !(snap_trig_flags[t] & LEVEL_TRIGGER_TRIPPED))
                d.put(" trip:%d", t);
            if ((fl & ~LEVEL_TRIGGER_TRIPPED) != (snap_trig_flags[t] & ~LEVEL_TRIGGER_TRIPPED))
                d.put(" tflags:%d:%x>%x", t, snap_trig_flags[t], fl);
            if (level_triggers[t].type == 1 && st != snap_trig_status[t])
                d.put(st ? " in:%d" : " out:%d", t);
            if (level_triggers[t].type == 0 && st)
                d.put(" cross:%d", t);
        }
        snap_trig_flags[t] = fl;
        snap_trig_status[t] = st;
    }
    snap_trig_count = level_trigger_count;
    if (snap_valid && level_exit_trigger != snap_exit && level_exit_trigger) {
        int xi = -1;
        for (int t = 0; t < level_trigger_count && t < MAX_LEVEL_TRIGGERS; t++)
            if (level_exit_trigger == level_triggers[t].name)
                xi = t;
        char nm[32];
        dump_name(nm, sizeof nm, level_exit_trigger);
        d.put(" exit:%d:%s", xi, nm);
    }
    snap_exit = level_exit_trigger;
    // the cutscene
    int cs = cutscene_entry_index(the_cutscene.data), pend = cutscene_name_index(cutscene_pending_name);
    int hook = script_hook_code(), conv = conversation_active.state;
    if (snap_valid) {
        char nm[32];
        if (cs != snap_cs) {
            dump_name(nm, sizeof nm, cs >= 0 ? cutscene_entry_name(cs) : "-");
            d.put(" cs:%s", nm);
        }
        if (the_cutscene.cur_sequence != snap_shot && cs >= 0)
            d.put(" shot:%d", the_cutscene.cur_sequence);
        if (pend != snap_pending) {
            dump_name(nm, sizeof nm, pend >= 0 ? cutscene_entry_name(pend) : "-");
            d.put(" pending:%s", nm);
        }
        if (strcmp(snap_cscript, cutscene_script_name)) {
            dump_name(nm, sizeof nm, cutscene_script_name[0] ? cutscene_script_name : "-");
            d.put(" cscript:%s", nm);
        }
        if (hook != snap_hook)
            d.put(" hook:%d>%d", snap_hook, hook);
        if (conv != snap_conv)
            d.put(" conv:%d>%d", snap_conv, conv);
    }
    snap_cs = cs; snap_shot = the_cutscene.cur_sequence; snap_pending = pend; snap_hook = hook; snap_conv = conv;
    memcpy(snap_cscript, cutscene_script_name, sizeof snap_cscript);
    // the script objects' actions: the action started (a cur_action of 0 or more other than the last one started),
    // and the object's end ("-"). Not the -1 between them: a looping one-action object goes 0, -1, 0 ... every frame.
    bool same_level = snap_valid && cur_level_index == snap_level;
    for (int k = 0; k < MAX_SCRIPT_OBJECTS; k++) {
        int a = k < script_object_count && script_objects[k].end_mode != -1 ? script_objects[k].cur_action : -2;
        if (!same_level)
            snap_so[k] = -2;
        if (a == -1)
            continue;
        if (same_level && a != snap_so[k])
            d.put(snap_so[k] == -2 ? " so:%d:->%d" : a == -2 ? " so:%d:%d>-" : " so:%d:%d>%d", k,
                  snap_so[k] == -2 ? a : snap_so[k], a);
        snap_so[k] = a;
    }
    for (int k = 0; k < MAX_CUTSCENE_SCRIPT_OBJECTS; k++) {
        int a = k < cutscene_script_object_count && cutscene_script_objects[k].end_mode != -1
                    ? cutscene_script_objects[k].cur_action : -2;
        if (!snap_valid)
            snap_cso[k] = -2;
        if (a == -1)
            continue;
        if (snap_valid && a != snap_cso[k])
            d.put(snap_cso[k] == -2 ? " cso:%d:->%d" : a == -2 ? " cso:%d:%d>-" : " cso:%d:%d>%d", k,
                  snap_cso[k] == -2 ? a : snap_cso[k], a);
        snap_cso[k] = a;
    }
    // the save's script variables, every level
    for (int l = 0; l < SAVEGAME_NUM_LEVELS; l++)
        ev_level_data(d, l);
    snap_level = cur_level_index;
    if (d.n > start)
        fprintf(f, "%s\n", d.b);
    if (!snap_valid) {
        // once per epoch: the name hashes of every level's flags, ints and floats
        for (int l = 0; l < NUM_LEVEL_SCRIPTS; l++) {
            const level_script_info &li = level_script_table[l];
            if (!li.num_flags && !li.num_ints && !li.num_floats)
                continue;
            dline n;
            n.put("N %d f", l);
            for (int k = 0; k < li.num_flags && li.flag_hashes; k++)
                n.put(k ? ",%x" : " %x", li.flag_hashes[k]);
            if (!li.num_flags || !li.flag_hashes)
                n.put(" -");
            n.put(" i");
            for (int k = 0; k < li.num_ints && li.int_hashes; k++)
                n.put(k ? ",%x" : " %x", li.int_hashes[k]);
            if (!li.num_ints || !li.int_hashes)
                n.put(" -");
            n.put(" d");
            for (int k = 0; k < li.num_floats && li.float_hashes; k++)
                n.put(k ? ",%x" : " %x", li.float_hashes[k]);
            if (!li.num_floats || !li.float_hashes)
                n.put(" -");
            fprintf(f, "%s\n", n.b);
        }
    }
    snap_valid = true;
}

static void dump_script_object_actions(dline &d, const script_object &so)
{
    d.put(" acts=");
    for (int a = 0; a < so.num_actions && a < 54; a++)
        d.put(a ? ",%d:%d:%d:%d" : "%d:%d:%d:%d", so.actions[a].type, so.actions[a].arg0c, so.actions[a].arg10,
              so.actions[a].flag14);
    if (!so.num_actions)
        d.put("-");
    char nm[40];
    dump_name(nm, sizeof nm, so.trigger[0] ? so.trigger : NULL);
    d.put(" path=%d trigger=%s", so.path != NULL, nm);
}

static void dump_scripts(FILE *f, int frame)
{
    // W: one line per unit
    for (int k = 0; k < NUM_SCRIPT_VARS;) {
        dline d;
        const char *unit = script_vars[k].unit;
        d.put("D %d W %s", frame, unit);
        for (; k < NUM_SCRIPT_VARS && script_vars[k].unit == unit; k++) {
            unsigned char b[512];
            sv_canon(script_vars[k], b);
            d.put(" %s=", script_vars[k].name);
            sv_format(d, script_vars[k], b);
        }
        fprintf(f, "%s\n", d.b);
    }
    // Q: the cutscene
    {
        cutscene &cs = the_cutscene;
        dline d;
        int ci = cutscene_entry_index(cs.data), pi = cutscene_name_index(cutscene_pending_name);
        char nm[32], pn[32], sn[40];
        dump_name(nm, sizeof nm, ci >= 0 ? cutscene_entry_name(ci) : "-");
        dump_name(pn, sizeof pn, pi >= 0 ? cutscene_entry_name(pi) : "-");
        dump_name(sn, sizeof sn, cutscene_script_name[0] ? cutscene_script_name : "-");
        d.put("D %d Q entry=%d name=%s shots=%d shot=%d fade=%d started=%d offset=%.9g end=%.9g vis=%d last=%.9g",
              frame, ci, nm, cs.num_sequences, cs.cur_sequence, cs.cur_fade_event, cs.sequence_started,
              (double)cs.time_offset, (double)cs.end_time, cs.vis_index, (double)cutscene_last_time);
        d.put(" fx=");
        for (int k = 0; k < MAX_CUTSCENE_SHOT_EFFECTS; k++)
            d.put(k ? ",%d" : "%d", cs.fx_handles[k]);
        d.put(" pending=%d pendname=%s actors=%d", pi, pn, cutscene_num_saved_actors);
        d.put(" cscript=%s ctime=%.9g cobjs=%d cnavs=%d hook=%d done=%d saved=%d gfcutscene=%d", sn,
              (double)cutscene_time, cutscene_script_object_count, cutscene_navpoint_count, script_hook_code(),
              cutscene_done_callback != NULL, cutscene_saved_frame_fn != NULL, (game_flags & GF_CUTSCENE) != 0);
        fprintf(f, "%s\n", d.b);
    }
    // E: triggers, exits, hooks, containers, conversation
    {
        dline d;
        d.put("D %d E", frame);
        for (int t = 0; t < level_trigger_count && t < MAX_LEVEL_TRIGGERS; t++)
            d.put(" trig%d=%x/%d", t, level_triggers[t].flags, trigger_status(level_triggers[t]));
        int xi = -1;
        for (int t = 0; t < level_trigger_count && t < MAX_LEVEL_TRIGGERS; t++)
            if (level_exit_trigger == level_triggers[t].name)
                xi = t;
        d.put(" exit=%d exitindex=%d pendexit=%08x returnpos=", level_exit_trigger ? xi : -1, level_exit_trigger_index,
              hash_str(level_pending_exit_name));
        d.fl(&level_exit_return_pos.x, 3);
        d.put(" block=%u frozen=%d restarting=%d nocutscenes=%d framecb=%d music=%d musictimer=", level_exit_block_flags,
              game_frozen, level_script_restarting, No_cutscenes, Do_frame_callback, level_music);
        d.ti(trem(level_music_stop_timer), false);
        d.put(" lc=");
        for (int k = 0; k < lc_entry_count && k < 50; k++)
            d.put("%d", lc_entries[k].flags & 1);
        if (!lc_entry_count)
            d.put("-");
        d.put(" avoid=");
        for (int k = 0; k < MAX_SCRIPT_AVOID_SPLINES; k++)
            d.put(k ? ",%d:%d" : "%d:%d", script_avoid_splines[k].key, script_avoid_splines[k].spline);
        d.put(" conv=%d speaker=%d calls=%d", conversation_active.state,
              conversation_active.speaker ? conversation_active.speaker->handle : -1, script_call_n);
        fprintf(f, "%s\n", d.b);
    }
    // Y: each level's script variables in the save (set flags by index, then the ints and floats)
    for (int l = 0; l < SAVEGAME_NUM_LEVELS; l++) {
        savegame_level_data &ld = savegame_state.levels[l];
        if (!ld.data || ld.size <= 0)
            continue;
        dline d;
        d.put("D %d Y %d flags=", frame, l);
        int nset = 0;
        for (unsigned k = 0; k < ld.num_flags && (int)(k >> 3) < ld.size; k++)
            if ((ld.data[k >> 3] >> (k & 7)) & 1)
                d.put(nset++ ? ",%u" : "%u", k);
        if (!nset)
            d.put("-");
        size_t vars = (ld.num_flags + ld.num_bits + 7) / 8;
        d.put(" ints=");
        for (int k = 0; k < ld.num_ints && vars + 4 * (size_t)(k + 1) <= (size_t)ld.size; k++) {
            int x;
            memcpy(&x, ld.data + vars + 4 * k, 4);
            d.put(k ? ",%d" : "%d", x);
        }
        if (!ld.num_ints)
            d.put("-");
        size_t fo = vars + 4 * (size_t)ld.num_ints;
        d.put(" floats=");
        for (int k = 0; k < ld.num_floats && fo + 4 * (size_t)(k + 1) <= (size_t)ld.size; k++) {
            float x;
            memcpy(&x, ld.data + fo + 4 * k, 4);
            d.put(k ? ",%.9g" : "%.9g", (double)x);
        }
        if (!ld.num_floats)
            d.put("-");
        fprintf(f, "%s\n", d.b);
    }
    // J / Z: the script objects' and cutscene script objects' action lists
    for (int k = 0; k < script_object_count && k < MAX_SCRIPT_OBJECTS; k++) {
        if (script_objects[k].end_mode == -1)
            continue;
        dline d;
        d.put("D %d J %d", frame, k);
        dump_script_object_actions(d, script_objects[k]);
        fprintf(f, "%s\n", d.b);
    }
    for (int k = 0; k < cutscene_script_object_count && k < MAX_CUTSCENE_SCRIPT_OBJECTS; k++) {
        const script_object &so = cutscene_script_objects[k];
        if (so.end_mode == -1)
            continue;
        dline d;
        d.put("D %d Z %d handle=%d endmode=%d action=%d,%d susp=%d hidden=%d timer=", frame, k, so.handle, so.end_mode,
              so.cur_action, so.num_actions, so.suspended, so.hidden);
        d.ti(trem(so.timer), false);
        dump_script_object_actions(d, so);
        fprintf(f, "%s\n", d.b);
    }
}

static void scripts_epoch()
{
    snap_valid = false;
    script_call_n = 0;
}

static LARGE_INTEGER trace_qpf;
static long long trace_ticks, trace_ticks_max;
static int trace_ticks_n;

static void trace_frame_body(int frame);
static void trace_frame(int frame)
{
    if (!trace_file || exp_repro_epochs == 0 || (trace_last > 0 && frame > trace_last))
        return;
    LARGE_INTEGER t0, t1;
    QueryPerformanceCounter(&t0);
    trace_frame_body(frame);
    QueryPerformanceCounter(&t1);
    long long d = t1.QuadPart - t0.QuadPart;
    trace_ticks += d;
    trace_ticks_n++;
    if (d > trace_ticks_max)
        trace_ticks_max = d;
    if (frame % 600 == 0 || frame == trace_last) {
        // the trace's own cost, in microseconds of wall time (a comment: trace-diff skips it, it differs per run)
        if (!trace_qpf.QuadPart)
            QueryPerformanceFrequency(&trace_qpf);
        double us = 1e6 / (double)trace_qpf.QuadPart;
        fprintf(trace_file, "# cost frame %d: %d frames traced, mean %.1f us, max %.1f us\n", frame, trace_ticks_n,
                trace_ticks_n ? (double)trace_ticks * us / trace_ticks_n : 0.0, (double)trace_ticks_max * us);
    }
}

static void trace_frame_body(int frame)
{
    fnv all, cam, party, living, objs, ai, cmb, fx, inv, story, lvl;
    int nl = 0, no = 0;
    for (Character *o = living_list.live_next; o && o != &living_list; o = o->live_next) {
        hash_character(living, o);
        if (o->type == 7)
            hash_character(party, o);
        hash_ai(ai, o);
        hash_combat(cmb, o);
        hash_status(fx, o);
        nl++;
    }
    hash_spells(fx);
    hash_inventory(inv);
    hash_story(story);
    hash_level(lvl);
    hash_camera_ext(cam);
    for (obj *o = obj_active_list.next; o && o != &obj_active_list; o = o->next) {
        if (o->is_living())
            continue;
        objs.i(o->handle);
        objs.i(o->type);
        objs.fs(&o->pos.x, 3);
        objs.fs((const float *)&o->orient, 9);
        objs.u(o->obj_flags);
        no++;
    }
    vector3 &ep = game_camera.get_pos();
    matrix3 &eo = game_camera.get_orient();
    cam.fs(&ep.x, 3);
    cam.fs((const float *)&eo, 9);
    cam.f(level_time);
    int t1 = Timestamp_ticker - exp_repro_ticker_base, t2 = Timestamp_realtime_ticker - exp_repro_realtime_base;
    int t3 = milliseconds_unpaused - exp_repro_unpaused_base;
    unsigned rs = rand_state(), rc = rand_calls();
    all.i(frame);
    all.u(rs);
    all.u(rc);
    all.i(t1);
    all.i(t2);
    all.i(t3);
    all.i(gameseq_state_cur);
    all.i(interface_cur_screen);
    all.i(game_flags);
    all.bytes(&cam.h, 8);
    all.bytes(&living.h, 8);
    all.bytes(&objs.h, 8);
    all.bytes(&ai.h, 8);
    all.bytes(&cmb.h, 8);
    all.bytes(&fx.h, 8);
    all.bytes(&inv.h, 8);
    all.bytes(&story.h, 8);
    all.bytes(&lvl.h, 8);
    fprintf(trace_file, "F %d r %08x %u t %d %d %d s %d %d %x h %016llx c %016llx p %016llx l %016llx %d o %016llx %d"
            " a %016llx k %016llx x %016llx i %016llx g %016llx v %016llx",
            frame, rs, rc, t1, t2, t3, gameseq_state_cur, interface_cur_screen, game_flags, all.h, cam.h, party.h,
            living.h, nl, objs.h, no, ai.h, cmb.h, fx.h, inv.h, story.h, lvl.h);
    if (trace_scripts) {
        // StateTraceScripts: three more hashes, not part of "h" (see above)
        fnv sw, sq, se;
        hash_scripts_w(sw);
        hash_scripts_q(sq);
        hash_scripts_e(se);
        fprintf(trace_file, " w %016llx q %016llx e %016llx", sw.h, sq.h, se.h);
    }
    fputc('\n', trace_file);
    bool dump = (trace_every > 0 && frame % trace_every == 0) || (frame >= trace_from && frame <= trace_to);
    if (dump) {
        char fl[200], o9[200], name[40];
        dump_floats(fl, sizeof fl, &ep.x, 3);
        dump_floats(o9, sizeof o9, (const float *)&eo, 9);
        fprintf(trace_file, "D %d G ticker %d %d %d level_time %.9g rand %08x %u cam%s%s\n", frame, t1, t2, t3,
                (double)level_time, rs, rc, fl, o9);
        for (Character *o = living_list.live_next; o && o != &living_list; o = o->live_next) {
            char pos[64], vel[64], dest[64];
            dump_name(name, sizeof name, o->name);
            dump_floats(pos, sizeof pos, &o->pos.x, 3);
            dump_floats(o9, sizeof o9, (const float *)&o->orient, 9);
            dump_floats(vel, sizeof vel, &o->velocity.x, 3);
            dump_floats(dest, sizeof dest, &o->ai.travel_dest.x, 3);
            fprintf(trace_file,
                    "D %d L %d %d %s pos%s orient%s hp %.9g ap %d flags %x layer %d anim %d mode %d submode %d target %d "
                    "dest%s vel%s speed %.9g oflags %x\n",
                    frame, o->handle, o->type, name, pos, o9, (double)o->hp, o->ap, o->flags, o->layer, o->cur_anim,
                    o->ai.mode, o->ai.submode, o->ai.target, dest, vel, (double)o->forward_speed, o->obj_flags);
        }
        for (obj *o = obj_active_list.next; o && o != &obj_active_list; o = o->next) {
            if (o->is_living())
                continue;
            char pos[64];
            dump_floats(pos, sizeof pos, &o->pos.x, 3);
            dump_floats(o9, sizeof o9, (const float *)&o->orient, 9);
            fprintf(trace_file, "D %d O %d %d pos%s orient%s oflags %x\n", frame, o->handle, o->type, pos, o9,
                    o->obj_flags);
        }
        for (Character *o = living_list.live_next; o && o != &living_list; o = o->live_next)
            dump_ai(trace_file, frame, o);
        dump_world(trace_file, frame);
        if (trace_scripts)
            dump_scripts(trace_file, frame);
    }
    if (trace_scripts) {
        script_events(trace_file, frame);
        script_call_n = 0;
        script_wrap_hooks();   // (again each frame: level_script_select puts the level's own hooks back)
    }
    if (trace_rand) {
        // the rand calls of the frame just run (they are in this line's rand state), by caller (image offset)
        int n = rand_log_n < 256 ? rand_log_n : 256;
        if (rand_log_n) {
            fprintf(trace_file, "R %d %d", frame, rand_log_n);
            for (int i = 0; i < n; i++)
                fprintf(trace_file, " %x<%x<%x", rand_log[i][0], rand_log[i][1], rand_log[i][2]);
            fputc('\n', trace_file);
        }
    }
    rand_log_n = 0;
    if (frame % 60 == 0 || frame == trace_last)
        fflush(trace_file);
}

#ifdef RUST_HARNESS
// RustHarness=2 (modern/rust_harness.cpp): the Rust trace of the same frame, before this side's (which resets the
// rand and script call logs it reads), and its epoch line.
void (*harness_dual_tick_hook)(int frame);
void (*harness_dual_epoch_hook)();
#endif

static void repro_tick(int frame)
{
    if (trace_rand && !rand_log_tid)
        rand_log_tid = GetCurrentThreadId();
#ifdef RUST_HARNESS
    if (harness_dual_tick_hook)
        harness_dual_tick_hook(frame);
#endif
    if (trace_on)
        trace_frame(frame);
    modern_agent_frame(frame);
}

static void repro_epoch()
{
#ifdef RUST_HARNESS
    if (harness_dual_epoch_hook)
        harness_dual_epoch_hook();
#endif
    if (!trace_on)
        return;
    if (!trace_file) {
        trace_file = fopen(trace_path, "w");
        if (!trace_file) {
            modern_log("repro: cannot write %s", trace_path);
            trace_on = 0;
            return;
        }
        setvbuf(trace_file, NULL, _IOFBF, 1 << 20);
        fprintf(trace_file, "# statetrace 1: FixedFrameTime %.6f s\n", (double)exp_repro_dt);
    }
    fprintf(trace_file, "E %d\n", exp_repro_epochs);
    fflush(trace_file);
    if (trace_scripts)
        scripts_epoch();
}

void modern_repro_init()
{
    if (!modern_host())
        return;
    trace_on = modern_ini_int("Debug", "StateTrace", 0) != 0;
    trace_every = modern_ini_int("Debug", "StateTraceEvery", 60);
    trace_from = modern_ini_int("Debug", "StateTraceDumpFrom", -1);
    trace_to = modern_ini_int("Debug", "StateTraceDumpTo", -1);
    trace_last = modern_ini_int("Debug", "StateTraceLast", 0);
    trace_rand = modern_ini_int("Debug", "StateTraceRand", 0) != 0;
    trace_scripts = trace_on && modern_ini_int("Debug", "StateTraceScripts", 0) != 0;
    char name[MAX_PATH];
    modern_ini_str("Debug", "StateTraceFile", "agent\\statetrace.txt", name, sizeof name);
    _snprintf(trace_path, MAX_PATH, "%s\\%s", modern_dir(), name);
    trace_path[MAX_PATH - 1] = 0;
    if (trace_on) {
        char dir[MAX_PATH];
        _snprintf(dir, MAX_PATH, "%s\\agent", modern_dir());
        CreateDirectoryA(dir, NULL);
        modern_log("repro: StateTrace to %s (dump every %d frames, and %d-%d)", trace_path, trace_every, trace_from,
                   trace_to);
        if (trace_scripts)
            modern_log("repro: StateTraceScripts: the level scripts' state too (w q e columns, T N lines)");
    }
    exp_repro_tick_hook = repro_tick;
    exp_repro_epoch_hook = repro_epoch;
}

void modern_repro_flush()
{
    if (trace_file)
        fflush(trace_file);
}
#endif // RUST_HARNESS_RETIRED

#elif !defined(FIXED_BUILD)
void modern_repro_init() {}
void modern_repro_flush() {}
#endif // FIXED_BUILD

#ifndef RUST_HARNESS_RETIRED

// ---- [Debug] PlantCrash=<frame> (round 12, main_loop, 2026-12-20; src/rust/notes/main_loop.md) ----
// One planted crash for the crash handler's acceptance: at that frame of a repeatable run ([Debug] FixedFrameTime on,
// exp_repro_virtual) the frame hook writes through a null pointer, so the exception goes through WinMain's unhandled-
// exception filter (modern_crash_filter -> RecordExceptionInfo) and errorlog.txt is written beside the exe. Off by
// default and outside repeatable runs. Chained in front of whichever frame hook the harness set (C++ or Rust), so it is
// the same in every 64-bit build; LoadSettings calls modern_plant_crash_init right after modern_repro_init. On the
// list "Before the switch" (a test key, not a game feature). Not original code.
#if defined(FIXED_BUILD) && defined(_WIN64)
static int plant_crash_frame;
static void (*plant_crash_prev_hook)(int frame);
static void plant_crash_tick(int frame)
{
    if (plant_crash_prev_hook)
        plant_crash_prev_hook(frame);
    if (exp_repro_virtual && frame == plant_crash_frame) {
        modern_log("repro: PlantCrash at frame %d (a null write)", frame);
        *(volatile int *)0 = 0x50c4a54;
    }
}
void modern_plant_crash_init()
{
    if (!modern_host())
        return;
    plant_crash_frame = modern_ini_int("Debug", "PlantCrash", 0);
    if (plant_crash_frame <= 0)
        return;
    plant_crash_prev_hook = exp_repro_tick_hook;
    exp_repro_tick_hook = plant_crash_tick;
    modern_log("repro: PlantCrash=%d (only while FixedFrameTime is on)", plant_crash_frame);
}
#else
void modern_plant_crash_init() {}
#endif

// ---- [Debug] FillAlloc and [Debug] AllocTrace (round 12, helper_a, 2026-12-20; modern/repro_alloc.h) -----------------
// Independent of the harness (the C++ or the Rust one): the keys are read by the first allocation that reaches here, so
// they are on from the first block after the static initialisers start. Raw Win32 and the C runtime only: nothing here
// may reach the game's operator new (it would recurse).
#if defined(FIXED_BUILD)
#include <stdlib.h>
#include "modern/repro_alloc.h"
#include "vsdk/os/memory.h"
extern int exp_repro_epochs;

extern "C" int modern_alloc_hooks = -1;
static int alloc_fill = -1;
static int alloc_trace_on;
static FILE *alloc_trace_file;
static DWORD alloc_main_thread;
static unsigned long long alloc_ordinal, alloc_others;
static int alloc_epoch_written = -1;
static volatile LONG alloc_loading;

static void alloc_load()
{
    // The compiler built-ins, not the Win32 calls: the 32-bit clang build uses VC6 headers, which declare InterlockedCompareExchange
    // for pointers and have no InterlockedIncrement64 (2026-12-22).
    if (__sync_val_compare_and_swap(&alloc_loading, 0, 1) != 0) {
        while (modern_alloc_hooks == -1)
            Sleep(0);
        return;
    }
    char ini[MAX_PATH], dir[MAX_PATH], buf[64];
    DWORD n = GetModuleFileNameA(NULL, dir, MAX_PATH);
    if (n == 0 || n >= MAX_PATH) {
        modern_alloc_hooks = 0;
        return;
    }
    char *slash = strrchr(dir, '\\');
    if (slash)
        *slash = 0;
    _snprintf(ini, MAX_PATH, "%s\\summonerfix.ini", dir);
    ini[MAX_PATH - 1] = 0;
    // Repeatable runs only (experimental/repro.cpp's keys, read the same way).
    char seed[32], dt[32];
    GetPrivateProfileStringA("Debug", "FixedSeed", "", seed, sizeof seed, ini);
    GetPrivateProfileStringA("Debug", "FixedFrameTime", "", dt, sizeof dt, ini);
    int repeatable = (seed[0] && atoi(seed) != -1) || dt[0];
    GetPrivateProfileStringA("Debug", "FillAlloc", "", buf, sizeof buf, ini);
    if (buf[0] && repeatable) {
        long v = strtol(buf, NULL, 0);
        if (v >= 0 && v <= 255)
            alloc_fill = (int)v;
    }
    alloc_trace_on = repeatable && GetPrivateProfileIntA("Debug", "AllocTrace", 0, ini) != 0;
    if (alloc_trace_on) {
        char name[MAX_PATH], path[MAX_PATH];
        GetPrivateProfileStringA("Debug", "AllocTraceFile", "agent\\alloctrace.txt", name, sizeof name, ini);
        _snprintf(path, MAX_PATH, "%s\\agent", dir);
        path[MAX_PATH - 1] = 0;
        CreateDirectoryA(path, NULL);
        _snprintf(path, MAX_PATH, "%s\\%s", dir, name);
        path[MAX_PATH - 1] = 0;
        alloc_trace_file = fopen(path, "w");
        if (alloc_trace_file) {
            setvbuf(alloc_trace_file, NULL, _IOFBF, 1 << 16);
            fprintf(alloc_trace_file, "# alloctrace 1: FillAlloc %d\n", alloc_fill);
        } else {
            alloc_trace_on = 0;
        }
    }
    alloc_main_thread = GetCurrentThreadId();
    modern_alloc_hooks = (alloc_fill >= 0 || alloc_trace_on) ? 1 : 0;
}

extern "C" void modern_alloc_note(int kind, unsigned long long size, const void *pool, unsigned int offset, void *p)
{
    if (modern_alloc_hooks == -1)
        alloc_load();
    if (!modern_alloc_hooks || p == NULL)
        return;
    if (alloc_fill >= 0)
        memset(p, alloc_fill, (size_t)size);
    if (!alloc_trace_on)
        return;
    if (GetCurrentThreadId() != alloc_main_thread) {
        __sync_fetch_and_add(&alloc_others, 1ULL);
        return;
    }
    if (alloc_epoch_written != exp_repro_epochs) {
        alloc_epoch_written = exp_repro_epochs;
        fprintf(alloc_trace_file, "# other threads so far: %llu\nE %d\n", alloc_others, exp_repro_epochs);
        fflush(alloc_trace_file);
    }
    alloc_ordinal++;
    if (kind == 0) {
        fprintf(alloc_trace_file, "%llu h %llu\n", alloc_ordinal, size);
    } else {
        char name[17];   // the Mempool's name (16 bytes, as Mempool::Copy's strcpy writes it)
        memcpy(name, ((const Mempool *)pool)->name, 16);
        name[16] = 0;
        for (char *c = name; *c; c++)
            if (*c == ' ')
                *c = '_';
        fprintf(alloc_trace_file, "%llu m %llu %s %u\n", alloc_ordinal, size, name[0] ? name : "-", offset);
    }
    if ((alloc_ordinal & 255) == 0)
        fflush(alloc_trace_file);
}
#endif // FIXED_BUILD
#endif // RUST_HARNESS_RETIRED
