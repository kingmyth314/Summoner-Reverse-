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
#include "modern/modern.h"
#include "modern/repro_rand.h"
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
#include <limits.h>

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
            RtlCaptureStackBackTrace(1, 3, bt, NULL);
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
#else
static unsigned int rand_state() { return 0; }   // the 32-bit clang build keeps the CRT's (state not readable)
static unsigned int rand_calls() { return 0; }
static volatile DWORD rand_log_tid;
static unsigned int rand_log[1][3];
static int rand_log_n;
#endif

#ifdef FIXED_BUILD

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
            " a %016llx k %016llx x %016llx i %016llx g %016llx v %016llx\n",
            frame, rs, rc, t1, t2, t3, gameseq_state_cur, interface_cur_screen, game_flags, all.h, cam.h, party.h,
            living.h, nl, objs.h, no, ai.h, cmb.h, fx.h, inv.h, story.h, lvl.h);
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

static void repro_tick(int frame)
{
    if (trace_rand && !rand_log_tid)
        rand_log_tid = GetCurrentThreadId();
    if (trace_on)
        trace_frame(frame);
    modern_agent_frame(frame);
}

static void repro_epoch()
{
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
    }
    exp_repro_tick_hook = repro_tick;
    exp_repro_epoch_hook = repro_epoch;
}

void modern_repro_flush()
{
    if (trace_file)
        fflush(trace_file);
}

#else
void modern_repro_init() {}
void modern_repro_flush() {}
#endif // FIXED_BUILD
