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
#include "modern/modern.h"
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
    void s(const char *t) { bytes(t, strnlen(t, 64)); }
};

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

static void trace_frame(int frame)
{
    if (!trace_file || exp_repro_epochs == 0 || (trace_last > 0 && frame > trace_last))
        return;
    fnv all, cam, party, living, objs;
    int nl = 0, no = 0;
    for (Character *o = living_list.live_next; o && o != &living_list; o = o->live_next) {
        hash_character(living, o);
        if (o->type == 7)
            hash_character(party, o);
        nl++;
    }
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
    fprintf(trace_file, "F %d r %08x %u t %d %d %d s %d %d %x h %016llx c %016llx p %016llx l %016llx %d o %016llx %d\n",
            frame, rs, rc, t1, t2, t3, gameseq_state_cur, interface_cur_screen, game_flags, all.h, cam.h, party.h,
            living.h, nl, objs.h, no);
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
