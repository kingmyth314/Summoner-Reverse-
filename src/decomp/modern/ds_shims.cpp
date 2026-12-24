// ds_shims.cpp - the device shims of the sound units, their device log and their check-mode recorder (round 9,
// helper_sound, 2026-12-17; src/rust/notes/ds_trace.md). Not original source. The 64-bit builds only (DS_SHIMS,
// modern/ds_shims.h).
//
// Proxies: ds_shim_DirectSoundCreate wraps the device in a ds_proxy, whose first field is a vtable of the shim
// functions in the slot order of vsdk/snd/ds.h's interfaces; every interface a shim hands out (CreateSoundBuffer,
// DuplicateSoundBuffer, QueryInterface) is wrapped the same way. A proxy is never freed (a few dozen bytes per
// buffer; a call after the last Release goes to the released object, as the original's would).
//
// The device log, [Debug] DsTrace=1 (FIXED_BUILD builds; DsTraceFile, default agent\dstrace.txt; DsTraceLast, default
// StateTraceLast; DsTraceBeforeEpoch): one line per call,
//     <frame> <m|t> <name> <object> <arguments> = <result> [<out values>]
// m: the game thread, t: another thread (the stream timer). Objects by kind and creation order (D device, B buffer,
// P 3D buffer, L listener, K property set; m mmio file, a ACM stream, r ACM driver, t timer), never a pointer.
// A name with '?' is an answer of the device that depends on real time (GetStatus, GetCurrentPosition,
// GetFrequency). Data as FNV-1a hashes (#...): what an Unlock leaves in the buffer, what mmioRead read, what
// acmStreamConvert wrote. Besides, "<frame> b blk <buffer> <n> #hash" for every 64 KiB written into one buffer
// (all its Unlocks in order, on any thread): a stream's data compared without the timer's chunking.
// "<frame> b wrt <ACM stream> <n> #hash" (round 10, 2026-12-18): the same per 16 KiB of what the stream's refills copied
// into the sound buffer, exactly the converter's count of bytes of each refill (not the rest of the unlocked area).
// With the key off each shim tests a flag (and, for check mode, one thread-local pointer).
//
// Check mode (ds_shim_rec_* / ds_shim_replay_*): see the header and ds_trace.md.
//
// Round 15 stage 1 (harness, 2026-12-23; src/rust/notes/harness_r15.md): the entry points of the writers, the handle table and
// the lock that the Rust host calls (ds_host_*, ds_trace_frame) are the Rust's (src/rust/pathfinding/src/host_ds/state.rs)
// under RUST_HOST_DS. [Debug] RustTraces=0 calls the C++ ones here, renamed cpp_ds_host_* and whole; 1 and 2 run the Rust's own
// table and writer, and hand the C++ table and writer the same events through the cpp_dt_*_locked pieces. One lock, the Rust's
// rs_ds_lock, orders both. Under RUST_DS_TRACE_RETIRED (link-build --retire ds_trace, with host_ds) this whole file is
// compiled out, the check-mode recorder with it (it serves --rust-check only).
#include "modern/ds_shims.h"

#if defined(RUST_DS_TRACE_RETIRED) && !defined(RUST_HOST_DS_RETIRED)
#error "--retire ds_trace needs host_ds in the list too: the C++ host's shims write their lines through this file"
#endif
#if defined(DS_SHIMS) && !defined(RUST_DS_TRACE_RETIRED)

#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <stdarg.h>
#include <stddef.h>
#include "modern/modern.h"
#ifdef FIXED_BUILD
#include "experimental/experimental.h"
#endif

// ---- methods ---------------------------------------------------------------------------------------------------------
enum {
    M_NONE, M_DS_CREATE, M_EAX_CREATE, M_CO_UNINIT, M_QI, M_ADDREF, M_RELEASE,
    M_DS_CSB, M_DS_DUP, M_DS_COOP,
    M_DSB_CAPS, M_DSB_POS, M_DSB_FREQ_GET, M_DSB_STATUS, M_DSB_LOCK, M_DSB_PLAY, M_DSB_FORMAT, M_DSB_VOL, M_DSB_PAN,
    M_DSB_FREQ, M_DSB_STOP, M_DSB_UNLOCK,
    M_3DB_MAX, M_3DB_MIN, M_3DB_MODE, M_3DB_POS, M_3DB_VEL,
    M_3DL_DOPPLER, M_3DL_ORIENT, M_3DL_POS, M_3DL_ROLLOFF, M_3DL_VEL, M_3DL_COMMIT,
    M_KS_GET, M_KS_SET, M_KS_SUPPORT,
    M_ACM_VERSION, M_ACM_ENUM, M_ACM_ENUM_CB, M_ACM_DETAILS, M_ACM_METRICS, M_ACM_DOPEN, M_ACM_DPRIO, M_ACM_DCLOSE,
    M_ACM_SOPEN, M_ACM_SCLOSE, M_ACM_SSIZE, M_ACM_PREP, M_ACM_CONVERT, M_ACM_UNPREP,
    M_MMIO_OPEN, M_MMIO_CLOSE, M_MMIO_SEEK, M_MMIO_READ, M_MMIO_DESCEND, M_MMIO_ASCEND, M_MMIO_GETINFO, M_MMIO_ADVANCE,
    M_MMIO_SETINFO,
    M_TIME_SET, M_TIME_KILL, M_TIME_BEGIN, M_TIME_END,
    M_UNSHIMMED,
    M_COUNT
};
static const char *const m_names[M_COUNT] = {
    "none", "DirectSoundCreate", "EAXDirectSoundCreate", "CoUninitialize", "query_interface", "add_ref", "release",
    "ds.create_sound_buffer", "ds.duplicate_sound_buffer", "ds.set_cooperative_level",
    "dsb.get_caps", "?dsb.get_current_position", "?dsb.get_frequency", "?dsb.get_status", "dsb.lock", "dsb.play",
    "dsb.set_format", "dsb.set_volume", "dsb.set_pan", "dsb.set_frequency", "dsb.stop", "dsb.unlock",
    "ds3db.set_max_distance", "ds3db.set_min_distance", "ds3db.set_mode", "ds3db.set_position", "ds3db.set_velocity",
    "ds3dl.set_doppler_factor", "ds3dl.set_orientation", "ds3dl.set_position", "ds3dl.set_rolloff_factor",
    "ds3dl.set_velocity", "ds3dl.commit_deferred_settings",
    "ksps.get", "ksps.set", "ksps.query_support",
    "acmGetVersion", "acmDriverEnum", "acm_enum_callback", "acmDriverDetails", "acmMetrics", "acmDriverOpen",
    "acmDriverPriority", "acmDriverClose", "acmStreamOpen", "acmStreamClose", "acmStreamSize",
    "acmStreamPrepareHeader", "acmStreamConvert", "acmStreamUnprepareHeader",
    "mmioOpen", "mmioClose", "mmioSeek", "mmioRead", "mmioDescend", "mmioAscend", "mmioGetInfo", "mmioAdvance",
    "mmioSetInfo",
    "timeSetEvent", "timeKillEvent", "timeBeginPeriod", "timeEndPeriod",
    "!unshimmed",
};

// Round 14 stage 2 (ds2, 2026-12-22; src/rust/notes/ds_host.md): under RUST_HOST_DS the forwarding below is the C++ host's
// reference, renamed cpp_ds_shim_*; the public ds_shim_* names are the Rust's (src/rust/pathfinding/src/host_ds.rs), which
// calls these under [Debug] RustHost=0 and in check mode (the recorder stays C++). Under RUST_HOST_DS_RETIRED (the
// rehearsal) the forwarding compiles out; the recorder, the tables and the C++ writer stay.
#ifdef RUST_HOST_DS
#define DS_NAME(n) cpp_##n
#else
#define DS_NAME(n) n
#endif

// ---- proxies ---------------------------------------------------------------------------------------------------------
struct ds_proxy {
    void **vtbl;                // first: the COM layout
    IUnknown *real;
    char kind;                  // 'D' 'B' 'P' 'L' 'K'
    int id;
};
// The Rust host's proxies have this layout (host_ds.rs asserts the same numbers).
static_assert(sizeof(ds_proxy) == 24 && offsetof(ds_proxy, real) == 8 && offsetof(ds_proxy, kind) == 16 &&
              offsetof(ds_proxy, id) == 20, "ds_proxy layout");

#ifdef RUST_HOST_DS
// Round 15: the lock is the Rust's (host_ds/state.rs), so that the entry points of either side take the same one.
extern "C" SRWLOCK rs_ds_lock;
#define ds_lock rs_ds_lock
#else
static SRWLOCK ds_lock = SRWLOCK_INIT;      // the proxy and handle tables, the log file
#endif
static int ds_kind_count[128];

#ifdef RUST_HOST_DS
// The proxies and their method tables are the Rust's (one family of objects for both hosts: a proxy the C++ host made
// in check mode is called through the same tables, which name the public ds_shim_* functions). Ids per kind in creation
// order, as before (an atomic count per kind in the Rust; the handles below keep ds_kind_count, other kinds).
extern "C" void *rs_ds_host_wrap(char kind, void *real);
extern "C" int rs_ds_host_is_proxy(const void *p);
static bool ds_is_proxy(const void *p) { return rs_ds_host_is_proxy(p) != 0; }
#else
extern void *ds_vt_D[], *ds_vt_B[], *ds_vt_P[], *ds_vt_L[], *ds_vt_K[];

static bool ds_is_proxy(const void *p)
{
    if (!p)
        return false;
    void **v = *(void ***)p;
    return v == ds_vt_D || v == ds_vt_B || v == ds_vt_P || v == ds_vt_L || v == ds_vt_K;
}
#endif
static ds_proxy *P(void *self) { return (ds_proxy *)self; }
template <class T> static T *R(void *self) { return (T *)P(self)->real; }
static void *ds_unwrap(void *p) { return ds_is_proxy(p) ? (void *)P(p)->real : p; }

static void *ds_wrap(char kind, void *real)
{
#ifdef RUST_HOST_DS
    return rs_ds_host_wrap(kind, real);
#else
    if (!real)
        return NULL;
    ds_proxy *p = (ds_proxy *)calloc(1, sizeof(ds_proxy));
    p->vtbl = kind == 'D' ? ds_vt_D : kind == 'B' ? ds_vt_B : kind == 'P' ? ds_vt_P : kind == 'L' ? ds_vt_L : ds_vt_K;
    p->real = (IUnknown *)real;
    p->kind = kind;
    AcquireSRWLockExclusive(&ds_lock);
    p->id = ++ds_kind_count[(int)kind];
    ReleaseSRWLockExclusive(&ds_lock);
    return p;
#endif
}

// Handles (mmio files, ACM streams and drivers, ACM driver ids, timers): value -> id, in creation order per kind; and
// the device log's 64 KiB block hashes of the data that came out of a handle (mmio reads, ACM conversions).
struct ds_handle {
    const void *h;
    char kind;
    int id;
    struct blocks { unsigned long long h; unsigned fill, n; } blk, wrt;
};
#define DS_HANDLES 512
static ds_handle ds_handles[DS_HANDLES];
static void dt_rs_handle_locked(char kind, const void *h, bool add);     // round 14: the Rust writer's table (below)

static void ds_table_add_locked(char kind, const void *h)     // a handle already in the table keeps its id
{
    int free_at = -1;
    bool known = false;
    for (int k = 0; k < DS_HANDLES; k++) {
        if (ds_handles[k].h == h && ds_handles[k].kind == kind) { known = true; break; }
        if (!ds_handles[k].h && free_at < 0)
            free_at = k;
    }
    if (!known && free_at >= 0) {
        memset(&ds_handles[free_at], 0, sizeof ds_handles[free_at]);
        ds_handles[free_at].h = h;
        ds_handles[free_at].kind = kind;
        ds_handles[free_at].id = ++ds_kind_count[(int)kind];
    }
}
static void ds_table_remove_locked(char kind, const void *h)
{
    for (int k = 0; k < DS_HANDLES; k++)
        if (ds_handles[k].h == h && ds_handles[k].kind == kind) {
            ds_handles[k].h = NULL;
            break;
        }
}
static int ds_table_id_locked(char kind, const void *h)
{
    for (int k = 0; k < DS_HANDLES; k++)
        if (ds_handles[k].h == h && ds_handles[k].kind == kind)
            return ds_handles[k].id;
    return 0;
}
static void ds_handle_add(char kind, const void *h)
{
    if (!h)
        return;
    AcquireSRWLockExclusive(&ds_lock);
    ds_table_add_locked(kind, h);
    dt_rs_handle_locked(kind, h, true);
    ReleaseSRWLockExclusive(&ds_lock);
}
static void ds_handle_remove(char kind, const void *h)
{
    AcquireSRWLockExclusive(&ds_lock);
    ds_table_remove_locked(kind, h);
    dt_rs_handle_locked(kind, h, false);
    ReleaseSRWLockExclusive(&ds_lock);
}
static int ds_handle_id(char kind, const void *h)
{
    AcquireSRWLockShared(&ds_lock);
    int id = ds_table_id_locked(kind, h);
    ReleaseSRWLockShared(&ds_lock);
    return id;
}

static unsigned long long ds_fnv(unsigned long long x, const void *p, size_t n)
{
    const unsigned char *c = (const unsigned char *)p;
    for (size_t k = 0; c && k < n; k++)
        x = (x ^ c[k]) * 1099511628211ull;
    return x;
}
#define DS_FNV0 1469598103934665603ull

// ---- the device log --------------------------------------------------------------------------------------------------
static int dt_on = -1;          // -1: not read yet; 1: the C++ writer is on
static FILE *dt_file;
static DWORD dt_main;
static int dt_last, dt_before_epoch, dt_epoch_seen = -1;
static int dt_readback;      // [Debug] DsReadBack=1 (round 14 stage 2, test only): each Set call asks the device back, logged on its line

// Round 14 stage 1 (2026-12-22, ds_trace.md "Round 14"): the same log written by the Rust (src/rust/pathfinding/src/
// ds_trace.rs) under [Debug] RustTraces=1 (the Rust only) or 2 (both; the Rust's file gets ".rs" before the extension). The
// C++ hands each event to the Rust under ds_lock, right after its own part, so both files see the threads in one order;
// frames and epochs are read once per event and passed to both.
#ifdef RUST_DS_TRACE
extern "C" {
int  rs_ds_trace_init(int both);
int  rs_ds_trace_prefix(int frame, int epochs, char *out, int cap);
void rs_ds_trace_line_locked(int epochs, const char *pre, int npre, const char *body, int nbody);
void rs_ds_trace_handle_add_locked(char kind, const void *h);
void rs_ds_trace_handle_remove_locked(char kind, const void *h);
void rs_ds_trace_blocks_locked(char kind, const void *h, const void *p, size_t n, int frame, int epochs);
void rs_ds_trace_refill_lock_locked(const void *buffer);
void rs_ds_trace_refill_convert_locked(const void *stream, size_t used);
void rs_ds_trace_refill_unlock_locked(const void *buffer, const void *p1, unsigned n1, const void *p2, unsigned n2, int frame,
                                      int epochs);
void rs_ds_trace_frame_locked(void);
// the host's settings and log for the Rust (modern.h's functions are C++ names)
int ds_trace_host_ini_int(const char *sec, const char *key, int def) { return modern_ini_int(sec, key, def); }
void ds_trace_host_ini_str(const char *sec, const char *key, const char *def, char *out, int size)
{
    modern_ini_str(sec, key, def, out, size);
}
const char *ds_trace_host_dir(void) { return modern_dir(); }
void ds_trace_host_log(const char *s) { modern_log("%s", s); }
}
static int dt_rs;               // 1: the Rust writer is on
#else
#define dt_rs 0
#endif
static inline bool dt_any() { return dt_on == 1 || dt_rs; }
static void dt_rs_handle_locked(char kind, const void *h, bool add)
{
#ifdef RUST_DS_TRACE
    if (dt_rs) {
        if (add)
            rs_ds_trace_handle_add_locked(kind, h);
        else
            rs_ds_trace_handle_remove_locked(kind, h);
    }
#else
    (void)kind;
    (void)h;
    (void)add;
#endif
}
static inline int dt_epochs()
{
#ifdef FIXED_BUILD
    return exp_repro_epochs;
#else
    return 0;
#endif
}

static void dt_init()
{
    AcquireSRWLockExclusive(&ds_lock);
    if (dt_on >= 0) {
        ReleaseSRWLockExclusive(&ds_lock);
        return;
    }
    dt_main = GetCurrentThreadId();
    int on = 0;
#ifdef FIXED_BUILD
    dt_readback = modern_host() && modern_ini_int("Debug", "DsReadBack", 0) != 0;
#ifdef RUST_DS_TRACE
    const int traces = modern_rust_traces();
#else
    const int traces = 0;
#endif
    if (modern_host() && modern_ini_int("Debug", "DsTrace", 0) != 0) {
#ifdef RUST_DS_TRACE
        if (traces >= 1)
            dt_rs = rs_ds_trace_init(traces == 2) == 1;
#endif
    }
    if (traces != 1 && modern_host() && modern_ini_int("Debug", "DsTrace", 0) != 0) {
        dt_last = modern_ini_int("Debug", "DsTraceLast", modern_ini_int("Debug", "StateTraceLast", 0));
        dt_before_epoch = modern_ini_int("Debug", "DsTraceBeforeEpoch", 0);
        char name[MAX_PATH], path[MAX_PATH], dir[MAX_PATH];
        modern_ini_str("Debug", "DsTraceFile", "agent\\dstrace.txt", name, sizeof name);
        _snprintf(path, MAX_PATH, "%s\\%s", modern_dir(), name);
        path[MAX_PATH - 1] = 0;
        _snprintf(dir, MAX_PATH, "%s\\agent", modern_dir());
        dir[MAX_PATH - 1] = 0;
        CreateDirectoryA(dir, NULL);
        dt_file = fopen(path, "w");
        if (dt_file) {
            setvbuf(dt_file, NULL, _IOFBF, 1 << 18);
            fprintf(dt_file, "# dstrace 1\n");
            modern_log("ds trace: %s", path);
            on = 1;
        } else {
            modern_log("ds trace: cannot write %s", path);
        }
    }
#endif
    dt_on = on;
    ReleaseSRWLockExclusive(&ds_lock);
}


// The window of the log. Round 14: the frame and the epoch count are read once per event (dt_frame, dt_epochs) and passed
// here and to the Rust, so the two writers of RustTraces=2 never see two values of a frame the game thread is changing.
static inline bool dt_window(int frame, int epochs)
{
#ifdef FIXED_BUILD
    if (epochs == 0 && !dt_before_epoch)
        return false;
    if (dt_last > 0 && frame > dt_last)
        return false;
    return true;
#else
    (void)frame;
    (void)epochs;
    return false;
#endif
}
static int dt_frame()
{
#ifdef FIXED_BUILD
    return exp_repro_frame;
#else
    return 0;
#endif
}

static void dt_epoch_locked(int epochs)     // the "E <epoch>" line that opens each epoch (the lock held)
{
#ifdef FIXED_BUILD
    if (epochs != dt_epoch_seen) {
        dt_epoch_seen = epochs;
        fprintf(dt_file, "E %d\n", epochs);
    }
#endif
}
// One whole call line (with its newline), under the lock: the C++ writer's (cpp), then the Rust's (its own frame and
// thread words rpre, then the C++'s argument words body).
static void dt_write(bool cpp, const char *line, const char *rpre, int nrpre, const char *body, int nbody)
{
    AcquireSRWLockExclusive(&ds_lock);
    int epochs = dt_epochs();
    if (cpp) {
        dt_epoch_locked(epochs);
        fputs(line, dt_file);
    }
#ifdef RUST_DS_TRACE
    if (nrpre > 0)
        rs_ds_trace_line_locked(epochs, rpre, nrpre, body, nbody);
#else
    (void)rpre;
    (void)nrpre;
    (void)body;
    (void)nbody;
#endif
    ReleaseSRWLockExclusive(&ds_lock);
}

// The data that came out of a handle (mmioRead and mmioAdvance's bytes, acmStreamConvert's output), hashed in 64 KiB
// blocks from the handle's opening on, one "<frame> b blk <handle> <n> #hash" line per block in the log's window. Not
// the bytes unlocked into a buffer: a stream refill unlocks the whole locked area but writes only what ACM produced,
// so what an Unlock covers depends on the play cursor (real time). The C++ writer's part; the lock held.
static void dt_hblocks_locked(char kind, const void *h, const void *p, size_t n, bool written, int frame, int epochs)
{
    const unsigned size = written ? 16384 : 65536;
    if (dt_on != 1 || !p || !n)
        return;
    const unsigned char *s = (const unsigned char *)p;
    bool emit = dt_window(frame, epochs);
    char line[96];
    ds_handle *x = NULL;
    for (int k = 0; k < DS_HANDLES && !x; k++)
        if (ds_handles[k].h == h && ds_handles[k].kind == kind)
            x = &ds_handles[k];
    if (x) {
        if (emit)
            dt_epoch_locked(epochs);
        ds_handle::blocks &b = written ? x->wrt : x->blk;
        for (size_t k = 0; k < n; k++) {
            if (b.fill == 0)
                b.h = DS_FNV0;
            b.h = (b.h ^ s[k]) * 1099511628211ull;
            if (++b.fill == size) {
                if (emit) {
                    snprintf(line, sizeof line, "%d b %s %c%d %u #%016llx\n", frame, written ? "wrt" : "blk", kind,
                             x->id, b.n, b.h);
                    fputs(line, dt_file);
                }
                b.n++;
                b.fill = 0;
            }
        }
    }
}
static void dt_hblocks(char kind, const void *h, const void *p, size_t n)
{
    if (!dt_any() || !p || !n)
        return;
    AcquireSRWLockExclusive(&ds_lock);
    int frame = dt_frame(), epochs = dt_epochs();
    dt_hblocks_locked(kind, h, p, n, false, frame, epochs);
#ifdef RUST_DS_TRACE
    if (dt_rs)
        rs_ds_trace_blocks_locked(kind, h, p, n, frame, epochs);
#endif
    ReleaseSRWLockExclusive(&ds_lock);
}

// A stream refill (snd_stream_fill_acm, C++ or Rust) on this thread: Lock, acmStreamConvert into the work buffer, the
// copy into the locked parts, Unlock. The converter's count says how many of the unlocked bytes the refill wrote.
static thread_local struct { const void *buffer; HACMSTREAM stream; size_t used; } dt_refill;

// The C++ writer's parts of the three (the unlock's with the lock held).
static void dt_refill_lock_cpp(const void *buffer)
{
    if (dt_on == 1) {
        dt_refill.buffer = buffer;
        dt_refill.stream = NULL;
    }
}
static void dt_refill_convert_cpp(HACMSTREAM s, size_t used)
{
    if (dt_refill.buffer) {
        dt_refill.stream = s;
        dt_refill.used = used;
    }
}
static void dt_refill_unlock_cpp_locked(const void *buffer, const void *p1, DWORD n1, const void *p2, DWORD n2, int frame, int epochs)
{
    if (dt_refill.buffer == buffer && dt_refill.stream) {
        size_t a = dt_refill.used < n1 ? dt_refill.used : n1, b = dt_refill.used - a;
        dt_hblocks_locked('a', dt_refill.stream, p1, a, true, frame, epochs);
        dt_hblocks_locked('a', dt_refill.stream, p2, b < n2 ? b : n2, true, frame, epochs);
    }
    dt_refill.buffer = NULL;
    dt_refill.stream = NULL;
}

static void dt_refill_lock(const void *buffer)          // a successful Lock
{
    dt_refill_lock_cpp(buffer);
#ifdef RUST_DS_TRACE
    if (dt_rs) {
        AcquireSRWLockExclusive(&ds_lock);
        rs_ds_trace_refill_lock_locked(buffer);
        ReleaseSRWLockExclusive(&ds_lock);
    }
#endif
}
static void dt_refill_convert(HACMSTREAM s, size_t used)   // a successful acmStreamConvert
{
    dt_refill_convert_cpp(s, used);
#ifdef RUST_DS_TRACE
    if (dt_rs) {
        AcquireSRWLockExclusive(&ds_lock);
        rs_ds_trace_refill_convert_locked(s, used);
        ReleaseSRWLockExclusive(&ds_lock);
    }
#endif
}
// Round 14: one lock for both parts (and both writers); the blocks are the same.
static void dt_refill_unlock(const void *buffer, const void *p1, DWORD n1, const void *p2, DWORD n2)
{
    AcquireSRWLockExclusive(&ds_lock);
    int frame = dt_frame(), epochs = dt_epochs();
    dt_refill_unlock_cpp_locked(buffer, p1, n1, p2, n2, frame, epochs);
#ifdef RUST_DS_TRACE
    if (dt_rs)
        rs_ds_trace_refill_unlock_locked(buffer, p1, n1, p2, n2, frame, epochs);
#endif
    ReleaseSRWLockExclusive(&ds_lock);
}

#ifdef RUST_HOST_DS
#define ds_trace_frame cpp_ds_trace_frame       // round 15: the public name is the Rust's (host_ds/state.rs)
#endif
extern "C" void ds_trace_frame(void)
{
    if (!dt_any())
        return;
    AcquireSRWLockExclusive(&ds_lock);
    if (dt_on == 1)
        fflush(dt_file);    // every frame: the run may end by the process being stopped
#ifdef RUST_DS_TRACE
    if (dt_rs)
        rs_ds_trace_frame_locked();
#endif
    ReleaseSRWLockExclusive(&ds_lock);
}

// ---- check mode: the per-thread recorder ----------------------------------------------------------------------------
struct ds_rec {
    unsigned short m;
    const void *obj;
    unsigned long long ah;      // the arguments' hash
    long long result;
    long long out[6];
    size_t boff[2], blen[2];    // the blobs (bytes the call wrote for its caller)
    char text[112];             // the arguments as logged (for the difference message)
};
struct ds_ts {
    int mode, depth;
    ds_rec *recs;
    size_t nrec, caprec, pos;
    unsigned char *blob;
    size_t nblob, capblob;
    int diffs;
    char first[480];
    unsigned char *scratch;     // Lock's area in replay
    size_t capscratch;
    unsigned char *mscratch;    // mmio's buffer in replay
    size_t capm;
};
static thread_local ds_ts *t_ts;
// ds_shim_suspend / _resume: the contexts put aside (an outer record or replay), innermost last.
#define DS_SUSPEND_MAX 8
static thread_local ds_ts *t_saved[DS_SUSPEND_MAX];
static thread_local int t_nsaved, t_suspend_lost;

static ds_ts *ds_ts_get()
{
    if (!t_ts)
        t_ts = (ds_ts *)calloc(1, sizeof(ds_ts));
    return t_ts;
}
extern "C" void ds_shim_suspend(void)
{
    if (t_nsaved >= DS_SUSPEND_MAX) {
        t_suspend_lost++;       // too deep: the calls stay in the outer context
        return;
    }
    t_saved[t_nsaved++] = t_ts;
    t_ts = NULL;                // idle; a check begun inside gets a context of its own
}
extern "C" void ds_shim_resume(void)
{
    if (t_suspend_lost > 0) {
        t_suspend_lost--;
        return;
    }
    if (t_nsaved <= 0)
        return;
    ds_ts *inner = t_ts;
    t_ts = t_saved[--t_nsaved];
    if (inner) {
        free(inner->recs);
        free(inner->blob);
        free(inner->scratch);
        free(inner->mscratch);
        free(inner);
    }
}
static void *ds_grow(void *p, size_t *cap, size_t need, size_t unit)
{
    if (need <= *cap)
        return p;
    size_t c = *cap ? *cap : 64;
    while (c < need)
        c *= 2;
    p = realloc(p, c * unit);
    *cap = c;
    return p;
}

extern "C" int ds_shim_mode(void) { return t_ts ? t_ts->mode : 0; }
extern "C" int ds_shim_rec_count(void) { return t_ts ? (int)t_ts->nrec : 0; }
extern "C" void ds_shim_rec_begin(void)
{
    ds_ts *t = ds_ts_get();
    if (t->mode) {
        t->depth++;
        return;
    }
    t->mode = 1;
    t->depth = 0;
    t->nrec = t->nblob = t->pos = 0;
    t->diffs = 0;
    t->first[0] = 0;
}
extern "C" void ds_shim_rec_end(void)
{
    ds_ts *t = ds_ts_get();
    if (t->depth > 0) {
        t->depth--;
        return;
    }
    if (t->mode == 1)
        t->mode = 0;
}
extern "C" void ds_shim_replay_begin(void)
{
    ds_ts *t = ds_ts_get();
    if (t->mode) {
        t->depth++;
        return;
    }
    t->mode = 2;
    t->depth = 0;
    t->pos = 0;
    t->diffs = 0;
    t->first[0] = 0;
}
static void ds_diff(ds_ts *t, const char *fmt, ...)
{
    if (t->diffs++ == 0) {
        va_list a;
        va_start(a, fmt);
        vsnprintf(t->first, sizeof t->first, fmt, a);
        va_end(a);
    }
}
extern "C" int ds_shim_replay_end(char *msg, int cap)
{
    ds_ts *t = ds_ts_get();
    if (t->depth > 0) {
        t->depth--;
        return 0;
    }
    if (t->mode != 2) {
        if (msg && cap > 0)
            msg[0] = 0;
        return 0;
    }
    if (t->pos < t->nrec)
        ds_diff(t, "missing: %u device call(s) the C++ made, from #%u %s %s", (unsigned)(t->nrec - t->pos),
                (unsigned)t->pos, m_names[t->recs[t->pos].m], t->recs[t->pos].text);
    t->mode = 0;
    int d = t->diffs;
    if (msg && cap > 0)
        snprintf(msg, cap, "%s", d ? t->first : "");
    t->nrec = t->nblob = t->pos = 0;
    return d;
}

// ---- one shim call ---------------------------------------------------------------------------------------------------
struct dsc {
    ds_ts *ts;
    int mode;                   // the thread's mode at the call
    bool log;
    int m;
    const void *obj;
    unsigned long long ah;
    long ri;                    // the record (record: reserved; replay: matched; -1 none)
    char buf[900];
    int n, argend;
    bool replayed;
    bool log_cpp;               // round 14: the C++ writer logs this call (log: either writer does)
    int npre;                   // the length of the frame and thread words in buf
    char rpre[24];              // the Rust writer's frame and thread words
    int nrpre;                  // their length; 0: the Rust writer does not log this call
    bool rb;                    // round 14 stage 2: [Debug] DsReadBack, a logged call outside check mode

    dsc(int method, const void *o) : m(method), obj(o), ah(DS_FNV0), ri(-1), n(0), argend(0), replayed(false), npre(0), nrpre(0)
    {
        if (dt_on < 0)
            dt_init();
        ts = t_ts;
        mode = ts ? ts->mode : 0;
        int frame = dt_frame(), epochs = dt_epochs();
        log_cpp = dt_on == 1 && mode != 2 && dt_window(frame, epochs);
#ifdef RUST_DS_TRACE
        if (dt_rs && mode != 2)
            nrpre = rs_ds_trace_prefix(frame, epochs, rpre, (int)sizeof rpre);
#endif
        log = log_cpp || nrpre > 0;
        rb = log && mode == 0 && dt_readback;
        if (log || mode) {
            if (log)
                put("%d %c ", frame, GetCurrentThreadId() == dt_main ? 'm' : 't');
            npre = n;
            put("%s", m_names[m]);
            if (o)
                obj_word(o);
        }
        ah = ds_fnv(ah, &m, sizeof m);
    }
    ~dsc()
    {
        if (log) {
            put("\n");
            dt_write(log_cpp, buf, rpre, nrpre, buf + npre, n - npre);
        }
    }
    bool on() const { return log || mode; }
    void put(const char *fmt, ...)
    {
        if (n >= (int)sizeof buf - 2)
            return;
        va_list a;
        va_start(a, fmt);
        int k = vsnprintf(buf + n, sizeof buf - 1 - n, fmt, a);
        va_end(a);
        if (k > 0)
            n = n + k < (int)sizeof buf - 1 ? n + k : (int)sizeof buf - 2;
    }
    void obj_word(const void *o)
    {
        if (ds_is_proxy(o))
            put(" %c%d", P((void *)o)->kind, P((void *)o)->id);
        else
            put(" ?%p", o);
    }
    void hword(char kind, const void *h)
    {
        int id = ds_handle_id(kind, h);
        if (id)
            put(" %c%d", kind, id);
        else if (h)
            put(" %c?", kind);
        else
            put(" null");
    }
    // arguments: hashed when a mode is on, written when logged
    void ai(long long v) { ah = ds_fnv(ah, &v, sizeof v); if (on()) put(" %lld", v); }
    void ax(unsigned long long v) { ah = ds_fnv(ah, &v, sizeof v); if (on()) put(" 0x%llx", v); }
    void af(float v) { ah = ds_fnv(ah, &v, sizeof v); if (on()) put(" %.9g", (double)v); }
    void ap(const void *p) { ah = ds_fnv(ah, &p, sizeof p); if (on()) obj_word(p); }      // a proxy
    void ah_(char kind, const void *h) { ah = ds_fnv(ah, &h, sizeof h); if (on()) hword(kind, h); }   // a handle
    void abytes(const void *p, size_t n_)
    {
        if (!on())
            return;     // the hash is only for the log and the recorder (a Convert's source, a format)
        unsigned long long x = ds_fnv(DS_FNV0, p, p ? n_ : 0);
        ah = ds_fnv(ah, &x, sizeof x);
        if (on())
            put(p ? " #%016llx" : " null", x);
    }
    void aguid(const GUID *g) { abytes(g, sizeof(GUID)); }
    void astr(const char *s)
    {
        const char *b = s ? strrchr(s, '\\') : NULL;
        b = b ? b + 1 : s;
        if (b) {
            ah = ds_fnv(ah, b, strlen(b));
            if (on()) {
                put(" ");
                for (const char *c = b; *c && n < (int)sizeof buf - 4; c++)
                    put("%c", *c == ' ' ? '_' : *c);
            }
        } else if (on()) {
            put(" null");
        }
    }
    // Before the real call. Record: the entry is reserved (so the entries of nested calls, the ACM enumeration's
    // callbacks, follow it). Replay: matched; returns true (the caller then answers from the record, rec()).
    bool pre()
    {
        argend = n;
        if (mode == 1) {
            ts->recs = (ds_rec *)ds_grow(ts->recs, &ts->caprec, ts->nrec + 1, sizeof(ds_rec));
            ri = (long)ts->nrec++;
            ds_rec *r = &ts->recs[ri];
            memset(r, 0, sizeof *r);
            r->m = (unsigned short)m;
            r->obj = obj;
            r->ah = ah;
            text_to(r->text, sizeof r->text);
            return false;
        }
        if (mode != 2)
            return false;
        replayed = true;
        size_t p = ts->pos;
        char mine[112];
        text_to(mine, sizeof mine);
        if (p < ts->nrec && ts->recs[p].m == m && ts->recs[p].obj == obj) {
            if (ts->recs[p].ah != ah)
                ds_diff(ts, "call #%u %s: arguments differ: C++ %s, Rust %s", (unsigned)p, m_names[m], ts->recs[p].text, mine);
            ts->pos = p + 1;
            ri = (long)p;
            return true;
        }
        for (size_t k = p + 1; k < ts->nrec && k < p + 17; k++)
            if (ts->recs[k].m == m && ts->recs[k].obj == obj) {
                ds_diff(ts, "call #%u: the Rust left out %u C++ call(s), first %s %s", (unsigned)p, (unsigned)(k - p),
                        m_names[ts->recs[p].m], ts->recs[p].text);
                if (ts->recs[k].ah != ah)
                    ds_diff(ts, "call #%u %s: arguments differ", (unsigned)k, m_names[m]);
                ts->pos = k + 1;
                ri = (long)k;
                return true;
            }
        ds_diff(ts, "call #%u: an extra Rust call %s %s (C++: %s %s)", (unsigned)p, m_names[m], mine,
                p < ts->nrec ? m_names[ts->recs[p].m] : "end", p < ts->nrec ? ts->recs[p].text : "");
        return true;
    }
    void text_to(char *d, size_t cap)
    {
        int s = 0;      // skip the frame and thread words of a logged line
        if (log) {
            int sp = 0;
            while (s < n && sp < 2)
                if (buf[s++] == ' ')
                    sp++;
        }
        snprintf(d, cap, "%.*s", n - s, buf + s);
    }
    ds_rec *rec() { return ri >= 0 ? &ts->recs[ri] : NULL; }
    long long rres(long long fail) { ds_rec *r = rec(); return r ? r->result : fail; }
    long long rout(int k, long long def) { ds_rec *r = rec(); return r ? r->out[k] : def; }
    size_t rblob(int k, void *dst, size_t cap)          // replay: copy a blob to the caller
    {
        ds_rec *r = rec();
        if (!r || !dst)
            return 0;
        size_t len = r->blen[k] < cap ? r->blen[k] : cap;
        memcpy(dst, ts->blob + r->boff[k], len);
        return r->blen[k];
    }
    // After the real call (record / off).
    void res(long long v)
    {
        if (mode == 1 && ri >= 0)
            ts->recs[ri].result = v;
        if (on())
            put(" = %lld", v);
    }
    void resx(long long v)
    {
        if (mode == 1 && ri >= 0)
            ts->recs[ri].result = v;
        if (on())
            put(" = 0x%llx", (unsigned long long)(unsigned)v);
    }
    void out(int k, long long v)
    {
        if (mode == 1 && ri >= 0)
            ts->recs[ri].out[k] = v;
        if (on())
            put(" %lld", v);
    }
    void out_silent(int k, long long v)
    {
        if (mode == 1 && ri >= 0)
            ts->recs[ri].out[k] = v;
    }
    void blob(int k, const void *p, size_t len)
    {
        if (mode != 1 || ri < 0)
            return;
        ts->blob = (unsigned char *)ds_grow(ts->blob, &ts->capblob, ts->nblob + len, 1);
        if (p && len)
            memcpy(ts->blob + ts->nblob, p, len);
        else
            len = 0;
        ts->recs[ri].boff[k] = ts->nblob;
        ts->recs[ri].blen[k] = len;
        ts->nblob += len;
    }
    void hash_word(const void *p, size_t len)
    {
        if (on())
            put(" #%016llx", ds_fnv(DS_FNV0, p, p ? len : 0));
    }
    // [Debug] DsReadBack (round 14 stage 2): the device's answer to the Get that matches a Set, after the Set's result:
    // " rb 0x<hr>" and, if the Get succeeded, its values (the Rust host writes the same words).
    void rb_hr(HRESULT h) { put(" rb 0x%llx", (unsigned long long)(unsigned)h); }
    void rb_f(float v) { put(" %.9g", (double)v); }
};

#ifdef RUST_HOST_DS
// ---- the Rust host's view of the tables and the writers (round 14 stage 2; notes ds_host.md) ------------------------
// The Rust shims (host_ds.rs) make the device calls and the argument words of each line themselves; the handle table (its
// ids), the lock and the two writers (the C++ dt_* and, through it, the Rust ds_trace.rs) stay here, so one table and one
// lock serve both hosts and both writers. The Rust host runs outside check mode only (mode 0: no replay, no record).
// Round 15 (harness, 2026-12-23): the public names are host_ds/state.rs's; these are its [Debug] RustTraces=0 side.
#define ds_host_line_begin cpp_ds_host_line_begin
#define ds_host_line_end cpp_ds_host_line_end
#define ds_host_handle_add cpp_ds_host_handle_add
#define ds_host_handle_remove cpp_ds_host_handle_remove
#define ds_host_handle_id cpp_ds_host_handle_id
#define ds_host_hblocks cpp_ds_host_hblocks
#define ds_host_refill_lock cpp_ds_host_refill_lock
#define ds_host_refill_convert cpp_ds_host_refill_convert
#define ds_host_refill_unlock cpp_ds_host_refill_unlock
extern "C" {
// A call line begins: the writers' frame and thread words (the C++ writer's into pre, the Rust writer's into rpre, as the
// dsc constructor). Returns bit 0: the C++ writer logs it, bit 1: either writer does, bit 2: [Debug] DsReadBack.
int ds_host_line_begin(char *pre, int cap, int *npre, char *rpre, int rcap, int *nrpre)
{
    if (dt_on < 0)
        dt_init();
    int frame = dt_frame(), epochs = dt_epochs();
    bool log_cpp = dt_on == 1 && dt_window(frame, epochs);
    int nr = 0;
#ifdef RUST_DS_TRACE
    if (dt_rs)
        nr = rs_ds_trace_prefix(frame, epochs, rpre, rcap);
#else
    (void)rpre;
    (void)rcap;
#endif
    *nrpre = nr;
    *npre = 0;
    bool log = log_cpp || nr > 0;
    if (log) {
        int k = snprintf(pre, cap, "%d %c ", frame, GetCurrentThreadId() == dt_main ? 'm' : 't');
        *npre = k < 0 ? 0 : k < cap ? k : cap - 1;
    }
    return (log_cpp ? 1 : 0) | (log ? 2 : 0) | (log && dt_readback ? 4 : 0);
}
// The whole line (pre + body + newline, NUL-terminated, n characters) to the writers (dt_write, as the dsc destructor).
void ds_host_line_end(int log_cpp, const char *line, int n, int npre, const char *rpre, int nrpre)
{
    dt_write(log_cpp != 0, line, rpre, nrpre, line + npre, n - npre);
}
void ds_host_handle_add(char kind, const void *h) { ds_handle_add(kind, h); }
void ds_host_handle_remove(char kind, const void *h) { ds_handle_remove(kind, h); }
int ds_host_handle_id(char kind, const void *h) { return ds_handle_id(kind, h); }
void ds_host_hblocks(char kind, const void *h, const void *p, size_t n) { dt_hblocks(kind, h, p, n); }
void ds_host_refill_lock(const void *buffer)
{
    if (dt_any())
        dt_refill_lock(buffer);
}
void ds_host_refill_convert(const void *stream, size_t used)
{
    if (dt_any())
        dt_refill_convert((HACMSTREAM)stream, used);
}
void ds_host_refill_unlock(const void *buffer, const void *p1, DWORD n1, const void *p2, DWORD n2)
{
    if (dt_any())
        dt_refill_unlock(buffer, p1, n1, p2, n2);
}
// The C++ table's and writer's pieces for state.rs under RustTraces 1 and 2, which takes the lock and feeds the Rust writer
// itself. cpp_dt_start opens both writers' files (dt_init, once; it takes the lock).
void cpp_dt_start(void)
{
    if (dt_on < 0)
        dt_init();
}
// The C++ writer's frame and thread words of a line into pre (0: it does not log this call).
int cpp_dt_prefix(int frame, int epochs, char *pre, int cap)
{
    if (dt_on != 1 || !dt_window(frame, epochs))
        return 0;
    int k = snprintf(pre, cap, "%d %c ", frame, GetCurrentThreadId() == dt_main ? 'm' : 't');
    return k < 0 ? 0 : k < cap ? k : cap - 1;
}
void cpp_dt_line_locked(int epochs, const char *line)
{
    dt_epoch_locked(epochs);
    fputs(line, dt_file);
}
void cpp_ds_table_add_locked(char kind, const void *h) { ds_table_add_locked(kind, h); }
void cpp_ds_table_remove_locked(char kind, const void *h) { ds_table_remove_locked(kind, h); }
int cpp_ds_table_id_locked(char kind, const void *h) { return ds_table_id_locked(kind, h); }
void cpp_dt_hblocks_locked(char kind, const void *h, const void *p, size_t n, int frame, int epochs)
{
    dt_hblocks_locked(kind, h, p, n, false, frame, epochs);
}
void cpp_dt_refill_lock(const void *buffer) { dt_refill_lock_cpp(buffer); }
void cpp_dt_refill_convert(const void *stream, size_t used) { dt_refill_convert_cpp((HACMSTREAM)stream, used); }
void cpp_dt_refill_unlock_locked(const void *buffer, const void *p1, DWORD n1, const void *p2, DWORD n2, int frame, int epochs)
{
    dt_refill_unlock_cpp_locked(buffer, p1, n1, p2, n2, frame, epochs);
}
void cpp_dt_flush_locked(void)
{
    if (dt_on == 1)
        fflush(dt_file);
}
}
// The offsets the Rust reads (host_ds.rs asserts the same numbers on its side): this compiler's Windows headers.
static_assert(sizeof(WAVEFORMATEX) == 18 && offsetof(WAVEFORMATEX, nSamplesPerSec) == 4 &&
              offsetof(WAVEFORMATEX, wBitsPerSample) == 14 && offsetof(WAVEFORMATEX, cbSize) == 16, "WAVEFORMATEX");
static_assert(offsetof(DSBUFFERDESC, dwFlags) == 4 && offsetof(DSBUFFERDESC, dwBufferBytes) == 8 &&
              offsetof(DSBUFFERDESC, lpwfxFormat) == 16, "DSBUFFERDESC");
static_assert(sizeof(DSBCAPS) == 20 && offsetof(DSBCAPS, dwFlags) == 4 && offsetof(DSBCAPS, dwBufferBytes) == 8, "DSBCAPS");
static_assert(offsetof(MMCKINFO, cksize) == 4 && offsetof(MMCKINFO, fccType) == 8 && offsetof(MMCKINFO, dwDataOffset) == 12,
              "MMCKINFO");
static_assert(offsetof(MMIOINFO, pchBuffer) == 32 && offsetof(MMIOINFO, pchNext) == 40 && offsetof(MMIOINFO, pchEndRead) == 48,
              "MMIOINFO");
static_assert(offsetof(ACMSTREAMHEADER, fdwStatus) == 4 && offsetof(ACMSTREAMHEADER, pbSrc) == 16 &&
              offsetof(ACMSTREAMHEADER, cbSrcLength) == 24 && offsetof(ACMSTREAMHEADER, cbSrcLengthUsed) == 28 &&
              offsetof(ACMSTREAMHEADER, pbDst) == 40 && offsetof(ACMSTREAMHEADER, cbDstLength) == 48 &&
              offsetof(ACMSTREAMHEADER, cbDstLengthUsed) == 52, "ACMSTREAMHEADER");
static_assert(offsetof(ACMDRIVERDETAILSA, szShortName) == 44, "ACMDRIVERDETAILSA");
#endif // RUST_HOST_DS

#ifndef RUST_HOST_DS_RETIRED     // the C++ host's forwarding (the reference; not in the rehearsal exe)
#define HR_FAIL ((long long)(HRESULT)0x80004005)
#define MM_FAIL 1   // MMSYSERR_ERROR

// ---- COM -------------------------------------------------------------------------------------------------------------
static HRESULT ds_create(int m, HRESULT(__stdcall *real)(const GUID *, IDirectSound **, IUnknown *), const GUID *guid,
                         IDirectSound **out, IUnknown *outer)
{
    dsc c(m, NULL);
    c.aguid(guid);
    c.ap(outer);
    if (c.pre()) {
        *out = (IDirectSound *)c.rout(0, 0);
        return (HRESULT)c.rres(HR_FAIL);
    }
    IDirectSound *ds = NULL;
    HRESULT r = real(guid, &ds, outer);
    void *p = r >= 0 ? ds_wrap('D', ds) : NULL;
    if (out)
        *out = (IDirectSound *)p;
    c.resx(r);
    c.out_silent(0, (long long)p);
    if (p)
        c.obj_word(p);
    return r;
}
extern "C" HRESULT __stdcall DS_NAME(ds_shim_DirectSoundCreate)(const GUID *guid, IDirectSound **out, IUnknown *outer)
{
    return ds_create(M_DS_CREATE, DirectSoundCreate, guid, out, outer);
}
extern "C" HRESULT __stdcall DS_NAME(ds_shim_EAXDirectSoundCreate)(const GUID *guid, IDirectSound **out, IUnknown *outer)
{
    return ds_create(M_EAX_CREATE, EAXDirectSoundCreate, guid, out, outer);
}
extern "C" void __stdcall DS_NAME(ds_shim_CoUninitialize)(void)
{
    dsc c(M_CO_UNINIT, NULL);
    if (c.pre())
        return;
    CoUninitialize();
}

static char ds_kind_of(const GUID *iid)
{
    if (!iid)
        return 0;
    if (IsEqualGUID(*iid, IID_IDirectSound3DBuffer)) return 'P';
    if (IsEqualGUID(*iid, IID_IDirectSound3DListener)) return 'L';
    if (IsEqualGUID(*iid, IID_IKsPropertySet)) return 'K';
    return 0;
}
extern "C" HRESULT DS_NAME(ds_shim_query_interface)(void *self, const GUID *iid, void **out)
{
    dsc c(M_QI, self);
    char kind = ds_kind_of(iid);
    if (kind) {
        c.ah = ds_fnv(c.ah, &kind, 1);
        if (c.on())
            c.put(" %c", kind);
    } else {
        c.aguid(iid);
    }
    if (c.pre()) {
        if (out)
            *out = (void *)c.rout(0, 0);
        return (HRESULT)c.rres(HR_FAIL);
    }
    void *o = NULL;
    HRESULT r = P(self)->real->QueryInterface(*iid, &o);
    void *p = o;
    if (r >= 0 && o) {
        if (kind)
            p = ds_wrap(kind, o);
        else if (c.on())
            c.put(" !unwrapped");
    }
    if (out)
        *out = p;
    c.resx(r);
    c.out_silent(0, (long long)p);
    if (p && kind)
        c.obj_word(p);
    return r;
}
extern "C" ULONG DS_NAME(ds_shim_add_ref)(void *self)
{
    dsc c(M_ADDREF, self);
    if (c.pre())
        return (ULONG)c.rres(0);
    ULONG r = P(self)->real->AddRef();
    c.res(r);
    return r;
}
extern "C" ULONG DS_NAME(ds_shim_release)(void *self)
{
    dsc c(M_RELEASE, self);
    if (c.pre())
        return (ULONG)c.rres(0);
    ULONG r = P(self)->real->Release();
    c.res(r);
    return r;
}

// ---- IDirectSound ----------------------------------------------------------------------------------------------------
static void ds_arg_format(dsc &c, const WAVEFORMATEX *f)
{
    if (!f) {
        c.abytes(NULL, 0);
        return;
    }
    c.ai(f->wFormatTag); c.ai(f->nChannels); c.ai((long long)f->nSamplesPerSec); c.ai(f->wBitsPerSample);
    c.abytes(f, sizeof(WAVEFORMATEX) + (f->wFormatTag != WAVE_FORMAT_PCM ? f->cbSize : 0));
}
extern "C" HRESULT DS_NAME(ds_shim_ds_create_sound_buffer)(void *self, const DSBUFFERDESC *desc, void **out, void *outer)
{
    dsc c(M_DS_CSB, self);
    c.ax(desc ? desc->dwFlags : 0);
    c.ai(desc ? (long long)desc->dwBufferBytes : -1);
    ds_arg_format(c, desc ? desc->lpwfxFormat : NULL);
    if (c.pre()) {
        if (out)
            *out = (void *)c.rout(0, 0);
        return (HRESULT)c.rres(HR_FAIL);
    }
    IDirectSoundBuffer *b = NULL;
    HRESULT r = R<IDirectSound>(self)->CreateSoundBuffer(desc, &b, (IUnknown *)outer);
    void *p = r >= 0 ? ds_wrap('B', b) : NULL;
    if (out)
        *out = p;
    c.resx(r);
    c.out_silent(0, (long long)p);
    if (p)
        c.obj_word(p);
    return r;
}
extern "C" HRESULT DS_NAME(ds_shim_ds_duplicate_sound_buffer)(void *self, void *src, void **out)
{
    dsc c(M_DS_DUP, self);
    c.ap(src);
    if (c.pre()) {
        if (out)
            *out = (void *)c.rout(0, 0);
        return (HRESULT)c.rres(HR_FAIL);
    }
    IDirectSoundBuffer *b = NULL;
    HRESULT r = R<IDirectSound>(self)->DuplicateSoundBuffer((IDirectSoundBuffer *)ds_unwrap(src), &b);
    void *p = r >= 0 ? ds_wrap('B', b) : NULL;
    if (out)
        *out = p;
    c.resx(r);
    c.out_silent(0, (long long)p);
    if (p)
        c.obj_word(p);
    return r;
}
extern "C" HRESULT DS_NAME(ds_shim_ds_set_cooperative_level)(void *self, HWND hwnd, DWORD level)
{
    dsc c(M_DS_COOP, self);
    c.ah = ds_fnv(c.ah, &hwnd, sizeof hwnd);
    c.ai(level);
    if (c.pre())
        return (HRESULT)c.rres(HR_FAIL);
    HRESULT r = R<IDirectSound>(self)->SetCooperativeLevel(hwnd, level);
    c.resx(r);
    return r;
}

// ---- IDirectSoundBuffer ----------------------------------------------------------------------------------------------
extern "C" HRESULT DS_NAME(ds_shim_dsb_get_caps)(void *self, DSBCAPS *caps)
{
    dsc c(M_DSB_CAPS, self);
    c.ai(caps ? (long long)caps->dwSize : -1);
    if (c.pre()) {
        c.rblob(0, caps, sizeof(DSBCAPS));
        return (HRESULT)c.rres(HR_FAIL);
    }
    HRESULT r = R<IDirectSoundBuffer>(self)->GetCaps(caps);
    c.resx(r);
    if (r >= 0 && caps) {
        c.put(" 0x%lx %lu", caps->dwFlags, caps->dwBufferBytes);
        c.blob(0, caps, sizeof(DSBCAPS));
    }
    return r;
}
extern "C" HRESULT DS_NAME(ds_shim_dsb_get_current_position)(void *self, DWORD *play, DWORD *write)
{
    dsc c(M_DSB_POS, self);
    c.ai(play != NULL);
    c.ai(write != NULL);
    if (c.pre()) {
        if (play) *play = (DWORD)c.rout(0, 0);
        if (write) *write = (DWORD)c.rout(1, 0);
        return (HRESULT)c.rres(HR_FAIL);
    }
    DWORD pl = 0, wr = 0;
    HRESULT r = R<IDirectSoundBuffer>(self)->GetCurrentPosition(play ? &pl : NULL, write ? &wr : NULL);
    if (play) *play = pl;
    if (write) *write = wr;
    c.resx(r);
    c.out(0, pl);
    c.out(1, wr);
    return r;
}
extern "C" HRESULT DS_NAME(ds_shim_dsb_get_frequency)(void *self, DWORD *freq)
{
    dsc c(M_DSB_FREQ_GET, self);
    if (c.pre()) {
        if (freq && c.rout(1, 0))
            *freq = (DWORD)c.rout(0, 0);
        return (HRESULT)c.rres(HR_FAIL);
    }
    HRESULT r = R<IDirectSoundBuffer>(self)->GetFrequency(freq);
    c.resx(r);
    if (r >= 0 && freq) {       // on failure the caller's value is not written (and not logged)
        c.out(0, *freq);
        c.out_silent(1, 1);
    }
    return r;
}
extern "C" HRESULT DS_NAME(ds_shim_dsb_get_status)(void *self, DWORD *status)
{
    dsc c(M_DSB_STATUS, self);
    if (c.pre()) {
        if (status && c.rout(1, 0))
            *status = (DWORD)c.rout(0, 0);
        return (HRESULT)c.rres(HR_FAIL);
    }
    HRESULT r = R<IDirectSoundBuffer>(self)->GetStatus(status);
    c.resx(r);
    if (r >= 0 && status) {
        c.out(0, *status);
        c.out_silent(1, 1);
    }
    return r;
}
extern "C" HRESULT DS_NAME(ds_shim_dsb_lock)(void *self, DWORD offset, DWORD bytes, void **p1, DWORD *n1, void **p2, DWORD *n2,
                                    DWORD flags)
{
    dsc c(M_DSB_LOCK, self);
    c.ai(offset); c.ai(bytes); c.ai(flags); c.ai(p2 != NULL);
    if (c.pre()) {
        HRESULT r = (HRESULT)c.rres(HR_FAIL);
        ds_rec *rc = c.rec();
        if (!rc || r < 0) {
            if (p1) *p1 = NULL;
            if (n1) *n1 = 0;
            if (p2) *p2 = NULL;
            if (n2) *n2 = 0;
            return rc ? r : (HRESULT)HR_FAIL;
        }
        size_t a = (size_t)rc->out[0], b = (size_t)rc->out[1];
        ds_ts *t = c.ts;
        // Room past n2: snd_stream_fill_acm copies dst_used - n1 bytes to p2, which ACM could make more than n2
        // (its output buffer is 0x2bf20 bytes); only n1 + n2 are compared.
        t->scratch = (unsigned char *)ds_grow(t->scratch, &t->capscratch, a + b + 0x2c000, 1);
        c.rblob(0, t->scratch, a);
        c.rblob(1, t->scratch + a, b);
        if (p1) *p1 = t->scratch;
        if (n1) *n1 = (DWORD)a;
        if (p2) *p2 = rc->out[2] ? t->scratch + a : NULL;
        if (n2) *n2 = (DWORD)b;
        return r;
    }
    HRESULT r = R<IDirectSoundBuffer>(self)->Lock(offset, bytes, p1, n1, p2, n2, flags);
    c.resx(r);
    if (r >= 0 && dt_any())
        dt_refill_lock(self);
    if (r >= 0) {
        DWORD a = n1 ? *n1 : 0, b = n2 ? *n2 : 0;
        c.out(0, a);
        c.out(1, b);
        c.out_silent(2, p2 && *p2);
        c.blob(0, p1 ? *p1 : NULL, a);      // what the area held, for the replay's copy
        c.blob(1, p2 ? *p2 : NULL, b);
    }
    return r;
}
extern "C" HRESULT DS_NAME(ds_shim_dsb_unlock)(void *self, void *p1, DWORD n1, void *p2, DWORD n2)
{
    dsc c(M_DSB_UNLOCK, self);
    c.ai(n1); c.ai(n2);
    unsigned long long h = c.on() ? ds_fnv(ds_fnv(DS_FNV0, p1, p1 ? n1 : 0), p2, p2 ? n2 : 0) : 0;
    if (c.pre()) {
        ds_rec *rc = c.rec();
        if (rc && (unsigned long long)rc->out[0] != h)
            ds_diff(c.ts, "dsb.unlock %s: the bytes written differ (C++ #%016llx, Rust #%016llx)", rc->text,
                    (unsigned long long)rc->out[0], h);
        return (HRESULT)c.rres(HR_FAIL);
    }
    if (c.on())
        c.put(" #%016llx", h);
    c.out_silent(0, (long long)h);
    if (dt_any())
        dt_refill_unlock(self, p1, p1 ? n1 : 0, p2, p2 ? n2 : 0);
    HRESULT r = R<IDirectSoundBuffer>(self)->Unlock(p1, n1, p2, n2);
    c.resx(r);
    return r;
}
extern "C" HRESULT DS_NAME(ds_shim_dsb_play)(void *self, DWORD reserved1, DWORD priority, DWORD flags)
{
    dsc c(M_DSB_PLAY, self);
    c.ai(reserved1); c.ai(priority); c.ai(flags);
    if (c.pre())
        return (HRESULT)c.rres(HR_FAIL);
    HRESULT r = R<IDirectSoundBuffer>(self)->Play(reserved1, priority, flags);
    c.resx(r);
    return r;
}
extern "C" HRESULT DS_NAME(ds_shim_dsb_set_format)(void *self, const WAVEFORMATEX *fmt)
{
    dsc c(M_DSB_FORMAT, self);
    ds_arg_format(c, fmt);
    if (c.pre())
        return (HRESULT)c.rres(HR_FAIL);
    HRESULT r = R<IDirectSoundBuffer>(self)->SetFormat(fmt);
    c.resx(r);
    if (c.rb) {     // DsReadBack: the format the buffer now has (its bytes, as many as GetFormat wrote)
        unsigned char back[64] = {};
        DWORD written = 0;
        HRESULT h = R<IDirectSoundBuffer>(self)->GetFormat((WAVEFORMATEX *)back, sizeof back, &written);
        c.rb_hr(h);
        if (h >= 0)
            c.put(" %lu #%016llx", written, ds_fnv(DS_FNV0, back, written < sizeof back ? written : sizeof back));
    }
    return r;
}
#define DS_SET1(fn, M, T, call, get)                                                                                   \
    extern "C" HRESULT DS_NAME(fn)(void *self, T v)                                                                    \
    {                                                                                                                  \
        dsc c(M, self);                                                                                                \
        c.ai((long long)v);                                                                                            \
        if (c.pre())                                                                                                   \
            return (HRESULT)c.rres(HR_FAIL);                                                                           \
        HRESULT r = R<IDirectSoundBuffer>(self)->call(v);                                                              \
        c.resx(r);                                                                                                     \
        if (c.rb) {                                                                                                    \
            T back = 0;                                                                                                \
            HRESULT h = R<IDirectSoundBuffer>(self)->get(&back);                                                       \
            c.rb_hr(h);                                                                                                \
            if (h >= 0)                                                                                                \
                c.put(" %lld", (long long)back);                                                                       \
        }                                                                                                              \
        return r;                                                                                                      \
    }
DS_SET1(ds_shim_dsb_set_volume, M_DSB_VOL, LONG, SetVolume, GetVolume)
DS_SET1(ds_shim_dsb_set_pan, M_DSB_PAN, LONG, SetPan, GetPan)
DS_SET1(ds_shim_dsb_set_frequency, M_DSB_FREQ, DWORD, SetFrequency, GetFrequency)
extern "C" HRESULT DS_NAME(ds_shim_dsb_stop)(void *self)
{
    dsc c(M_DSB_STOP, self);
    if (c.pre())
        return (HRESULT)c.rres(HR_FAIL);
    HRESULT r = R<IDirectSoundBuffer>(self)->Stop();
    c.resx(r);
    return r;
}

// ---- IDirectSound3DBuffer / IDirectSound3DListener -------------------------------------------------------------------
#define DS_F1(fn, M, I, call, get)                                                                                     \
    extern "C" HRESULT DS_NAME(fn)(void *self, float d, DWORD apply)                                                   \
    {                                                                                                                  \
        dsc c(M, self);                                                                                                \
        c.af(d); c.ai(apply);                                                                                          \
        if (c.pre())                                                                                                   \
            return (HRESULT)c.rres(HR_FAIL);                                                                           \
        HRESULT r = R<I>(self)->call(d, apply);                                                                        \
        c.resx(r);                                                                                                     \
        if (c.rb) {                                                                                                    \
            float back = 0;                                                                                            \
            HRESULT h = R<I>(self)->get(&back);                                                                        \
            c.rb_hr(h);                                                                                                \
            if (h >= 0)                                                                                                \
                c.rb_f(back);                                                                                          \
        }                                                                                                              \
        return r;                                                                                                      \
    }
#define DS_F3(fn, M, I, call, get)                                                                                     \
    extern "C" HRESULT DS_NAME(fn)(void *self, float x, float y, float z, DWORD apply)                                 \
    {                                                                                                                  \
        dsc c(M, self);                                                                                                \
        c.af(x); c.af(y); c.af(z); c.ai(apply);                                                                        \
        if (c.pre())                                                                                                   \
            return (HRESULT)c.rres(HR_FAIL);                                                                           \
        HRESULT r = R<I>(self)->call(x, y, z, apply);                                                                  \
        c.resx(r);                                                                                                     \
        if (c.rb) {                                                                                                    \
            float back[3] = {};                                                                                        \
            HRESULT h = R<I>(self)->get(back);                                                                         \
            c.rb_hr(h);                                                                                                \
            if (h >= 0) {                                                                                              \
                c.rb_f(back[0]); c.rb_f(back[1]); c.rb_f(back[2]);                                                     \
            }                                                                                                          \
        }                                                                                                              \
        return r;                                                                                                      \
    }
DS_F1(ds_shim_ds3db_set_max_distance, M_3DB_MAX, IDirectSound3DBuffer, SetMaxDistance, GetMaxDistance)
DS_F1(ds_shim_ds3db_set_min_distance, M_3DB_MIN, IDirectSound3DBuffer, SetMinDistance, GetMinDistance)
DS_F3(ds_shim_ds3db_set_position, M_3DB_POS, IDirectSound3DBuffer, SetPosition, GetPosition)
DS_F3(ds_shim_ds3db_set_velocity, M_3DB_VEL, IDirectSound3DBuffer, SetVelocity, GetVelocity)
extern "C" HRESULT DS_NAME(ds_shim_ds3db_set_mode)(void *self, DWORD mode, DWORD apply)
{
    dsc c(M_3DB_MODE, self);
    c.ai(mode); c.ai(apply);
    if (c.pre())
        return (HRESULT)c.rres(HR_FAIL);
    HRESULT r = R<IDirectSound3DBuffer>(self)->SetMode(mode, apply);
    c.resx(r);
    if (c.rb) {
        DWORD back = 0;
        HRESULT h = R<IDirectSound3DBuffer>(self)->GetMode(&back);
        c.rb_hr(h);
        if (h >= 0)
            c.put(" %lld", (long long)back);
    }
    return r;
}
DS_F1(ds_shim_ds3dl_set_doppler_factor, M_3DL_DOPPLER, IDirectSound3DListener, SetDopplerFactor, GetDopplerFactor)
DS_F1(ds_shim_ds3dl_set_rolloff_factor, M_3DL_ROLLOFF, IDirectSound3DListener, SetRolloffFactor, GetRolloffFactor)
DS_F3(ds_shim_ds3dl_set_position, M_3DL_POS, IDirectSound3DListener, SetPosition, GetPosition)
DS_F3(ds_shim_ds3dl_set_velocity, M_3DL_VEL, IDirectSound3DListener, SetVelocity, GetVelocity)
extern "C" HRESULT DS_NAME(ds_shim_ds3dl_set_orientation)(void *self, float fx, float fy, float fz, float tx, float ty, float tz,
                                                 DWORD apply)
{
    dsc c(M_3DL_ORIENT, self);
    c.af(fx); c.af(fy); c.af(fz); c.af(tx); c.af(ty); c.af(tz); c.ai(apply);
    if (c.pre())
        return (HRESULT)c.rres(HR_FAIL);
    HRESULT r = R<IDirectSound3DListener>(self)->SetOrientation(fx, fy, fz, tx, ty, tz, apply);
    c.resx(r);
    if (c.rb) {
        float front[3] = {}, top[3] = {};
        HRESULT h = R<IDirectSound3DListener>(self)->GetOrientation(front, top);
        c.rb_hr(h);
        if (h >= 0) {
            c.rb_f(front[0]); c.rb_f(front[1]); c.rb_f(front[2]);
            c.rb_f(top[0]); c.rb_f(top[1]); c.rb_f(top[2]);
        }
    }
    return r;
}
extern "C" HRESULT DS_NAME(ds_shim_ds3dl_commit_deferred_settings)(void *self)
{
    dsc c(M_3DL_COMMIT, self);
    if (c.pre())
        return (HRESULT)c.rres(HR_FAIL);
    HRESULT r = R<IDirectSound3DListener>(self)->CommitDeferredSettings();
    c.resx(r);
    return r;
}

// ---- IKsPropertySet --------------------------------------------------------------------------------------------------
extern "C" HRESULT DS_NAME(ds_shim_ksps_get)(void *self, const GUID *set, ULONG id, void *inst, ULONG inst_len, void *data,
                                    ULONG len, ULONG *returned)
{
    dsc c(M_KS_GET, self);
    c.aguid(set); c.ai(id); c.abytes(inst, inst ? inst_len : 0); c.ai(len);
    if (c.pre()) {
        c.rblob(0, data, len);
        if (returned)
            *returned = (ULONG)c.rout(0, 0);
        return (HRESULT)c.rres(HR_FAIL);
    }
    ULONG ret = 0;
    HRESULT r = R<IKsPropertySet>(self)->Get(*set, id, inst, inst_len, data, len, &ret);
    if (returned)
        *returned = ret;
    c.resx(r);
    c.out(0, ret);
    c.hash_word(data, r >= 0 ? len : 0);
    c.blob(0, data, r >= 0 ? len : 0);
    return r;
}
extern "C" HRESULT DS_NAME(ds_shim_ksps_set)(void *self, const GUID *set, ULONG id, void *inst, ULONG inst_len, void *data,
                                    ULONG len)
{
    dsc c(M_KS_SET, self);
    c.aguid(set); c.ai(id); c.abytes(inst, inst ? inst_len : 0); c.abytes(data, len);
    if (c.pre())
        return (HRESULT)c.rres(HR_FAIL);
    HRESULT r = R<IKsPropertySet>(self)->Set(*set, id, inst, inst_len, data, len);
    c.resx(r);
    if (c.rb && len <= 512) {      // DsReadBack: the property read back into a buffer of the same size
        unsigned char back[512] = {};
        ULONG ret = 0;
        HRESULT h = R<IKsPropertySet>(self)->Get(*set, id, inst, inst_len, back, len, &ret);
        c.rb_hr(h);
        if (h >= 0)
            c.put(" %lu #%016llx", ret, ds_fnv(DS_FNV0, back, len));
    }
    return r;
}
extern "C" HRESULT DS_NAME(ds_shim_ksps_query_support)(void *self, const GUID *set, ULONG id, ULONG *support)
{
    dsc c(M_KS_SUPPORT, self);
    c.aguid(set); c.ai(id);
    if (c.pre()) {
        if (support)
            *support = (ULONG)c.rout(0, 0);
        return (HRESULT)c.rres(HR_FAIL);
    }
    ULONG s = 0;
    HRESULT r = R<IKsPropertySet>(self)->QuerySupport(*set, id, &s);
    if (support)
        *support = s;
    c.resx(r);
    c.out(0, s);
    return r;
}

// ---- the vtables (slot order of vsdk/snd/ds.h) -----------------------------------------------------------------------
// The slots the sound units never call log "!unshimmed" and fail (E_NOTIMPL): extra arguments are harmless on x64.
#ifdef RUST_HOST_DS
extern "C" HRESULT cpp_ds_unshimmed(void *self);    // the Rust's tables call it through ds_rs_unshimmed
#define ds_unshimmed cpp_ds_unshimmed
extern "C"
#else
static
#endif
HRESULT ds_unshimmed(void *self)
{
    dsc c(M_UNSHIMMED, self);
    c.pre();
    if (c.on())
        c.put(" = E_NOTIMPL");
    return (HRESULT)0x80004001;
}
#ifndef RUST_HOST_DS     // under RUST_HOST_DS the tables are the Rust's (host_ds.rs, the same slots)
#define U (void *)ds_unshimmed
#define F(f) (void *)(f)
#define IUNK F(ds_shim_query_interface), F(ds_shim_add_ref), F(ds_shim_release)
void *ds_vt_D[] = { IUNK, F(ds_shim_ds_create_sound_buffer), U, F(ds_shim_ds_duplicate_sound_buffer),
                    F(ds_shim_ds_set_cooperative_level), U, U, U, U };
void *ds_vt_B[] = { IUNK, F(ds_shim_dsb_get_caps), F(ds_shim_dsb_get_current_position), U, U, U,
                    F(ds_shim_dsb_get_frequency), F(ds_shim_dsb_get_status), U, F(ds_shim_dsb_lock), F(ds_shim_dsb_play),
                    U, F(ds_shim_dsb_set_format), F(ds_shim_dsb_set_volume), F(ds_shim_dsb_set_pan),
                    F(ds_shim_dsb_set_frequency), F(ds_shim_dsb_stop), F(ds_shim_dsb_unlock), U };
void *ds_vt_P[] = { IUNK, U, U, U, U, U, U, U, U, U, U, U, U, U, F(ds_shim_ds3db_set_max_distance),
                    F(ds_shim_ds3db_set_min_distance), F(ds_shim_ds3db_set_mode), F(ds_shim_ds3db_set_position),
                    F(ds_shim_ds3db_set_velocity) };
void *ds_vt_L[] = { IUNK, U, U, U, U, U, U, U, U, U, F(ds_shim_ds3dl_set_doppler_factor),
                    F(ds_shim_ds3dl_set_orientation), F(ds_shim_ds3dl_set_position),
                    F(ds_shim_ds3dl_set_rolloff_factor), F(ds_shim_ds3dl_set_velocity),
                    F(ds_shim_ds3dl_commit_deferred_settings) };
void *ds_vt_K[] = { IUNK, F(ds_shim_ksps_get), F(ds_shim_ksps_set), F(ds_shim_ksps_query_support) };
#undef U
#undef F
#undef IUNK
// The slot counts against ds.h's interfaces (IUnknown's 3 + each interface's own).
static_assert(sizeof ds_vt_D / sizeof(void *) == 3 + 8, "IDirectSound slots");
static_assert(sizeof ds_vt_B / sizeof(void *) == 3 + 18, "IDirectSoundBuffer slots");
static_assert(sizeof ds_vt_P / sizeof(void *) == 3 + 18, "IDirectSound3DBuffer slots");
static_assert(sizeof ds_vt_L / sizeof(void *) == 3 + 15, "IDirectSound3DListener slots");
static_assert(sizeof ds_vt_K / sizeof(void *) == 3 + 3, "IKsPropertySet slots");
#endif // !RUST_HOST_DS

// ---- ACM -------------------------------------------------------------------------------------------------------------
extern "C" DWORD DS_NAME(ds_shim_acmGetVersion)(void)
{
    dsc c(M_ACM_VERSION, NULL);
    if (c.pre())
        return (DWORD)c.rres(0);
    DWORD r = acmGetVersion();
    c.resx(r);
    return r;
}
static thread_local ACMDRIVERENUMCB t_enum_fn;
static BOOL CALLBACK ds_enum_tramp(HACMDRIVERID id, DWORD_PTR instance, DWORD support)
{
    dsc c(M_ACM_ENUM_CB, NULL);
    ds_handle_add('i', id);   // the driver ids by the order of the enumeration
    c.ah_('i', id); c.ax(support);
    c.pre();
    c.out_silent(0, (long long)id);
    c.out_silent(1, support);
    BOOL r = t_enum_fn(id, instance, support);
    c.res(r);
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_acmDriverEnum)(ACMDRIVERENUMCB fn, DWORD_PTR instance, DWORD flags)
{
    dsc c(M_ACM_ENUM, NULL);
    c.ai((long long)instance); c.ax(flags);
    if (c.pre()) {
        // The callbacks the C++'s enumeration made, made again to the Rust's callback with the same arguments.
        ds_ts *t = c.ts;
        while (t->pos < t->nrec && t->recs[t->pos].m == M_ACM_ENUM_CB) {
            ds_rec *cb = &t->recs[t->pos++];
            long long want = cb->result;
            BOOL got = fn((HACMDRIVERID)cb->out[0], instance, (DWORD)cb->out[1]);
            if ((got != 0) != (want != 0))
                ds_diff(t, "acm_enum_callback %s: the Rust's callback returned %d, the C++'s %lld", cb->text, got, want);
            if (!got)
                break;
        }
        return (MMRESULT)c.rres(MM_FAIL);
    }
    ACMDRIVERENUMCB saved = t_enum_fn;
    t_enum_fn = fn;
    MMRESULT r = acmDriverEnum(ds_enum_tramp, instance, flags);
    t_enum_fn = saved;
    c.res(r);
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_acmDriverDetailsA)(HACMDRIVERID id, LPACMDRIVERDETAILSA details, DWORD flags)
{
    dsc c(M_ACM_DETAILS, NULL);
    c.ah_('i', id); c.ai(details ? (long long)details->cbStruct : -1); c.ax(flags);
    size_t sz = details ? details->cbStruct : 0;
    if (sz > sizeof(ACMDRIVERDETAILSA))
        sz = sizeof(ACMDRIVERDETAILSA);
    if (c.pre()) {
        c.rblob(0, details, sz);
        return (MMRESULT)c.rres(MM_FAIL);
    }
    MMRESULT r = acmDriverDetailsA(id, details, flags);
    c.res(r);
    if (r == 0 && details) {
        c.astr(details->szShortName);
        c.blob(0, details, sz);
    }
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_acmMetrics)(HACMOBJ obj, UINT metric, LPVOID out)
{
    dsc c(M_ACM_METRICS, NULL);
    c.ah_('i', obj); c.ai(metric);
    if (c.pre()) {
        c.rblob(0, out, sizeof(DWORD));
        return (MMRESULT)c.rres(MM_FAIL);
    }
    MMRESULT r = acmMetrics(obj, metric, out);
    c.res(r);
    if (r == 0 && out) {
        c.out(0, *(DWORD *)out);
        c.blob(0, out, sizeof(DWORD));
    }
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_acmDriverOpen)(LPHACMDRIVER out, HACMDRIVERID id, DWORD flags)
{
    dsc c(M_ACM_DOPEN, NULL);
    c.ah_('i', id); c.ax(flags);
    if (c.pre()) {
        if (out)
            *out = (HACMDRIVER)c.rout(0, 0);
        return (MMRESULT)c.rres(MM_FAIL);
    }
    MMRESULT r = acmDriverOpen(out, id, flags);
    c.res(r);
    if (r == 0 && out) {
        ds_handle_add('r', *out);
        c.out_silent(0, (long long)*out);
        c.hword('r', *out);
    }
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_acmDriverPriority)(HACMDRIVERID id, DWORD priority, DWORD flags)
{
    dsc c(M_ACM_DPRIO, NULL);
    c.ah_('i', id); c.ai(priority); c.ax(flags);
    if (c.pre())
        return (MMRESULT)c.rres(MM_FAIL);
    MMRESULT r = acmDriverPriority(id, priority, flags);
    c.res(r);
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_acmDriverClose)(HACMDRIVER h, DWORD flags)
{
    dsc c(M_ACM_DCLOSE, NULL);
    c.ah_('r', h); c.ax(flags);
    if (c.pre())
        return (MMRESULT)c.rres(MM_FAIL);
    MMRESULT r = acmDriverClose(h, flags);
    c.res(r);
    if (r == 0)
        ds_handle_remove('r', h);
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_acmStreamOpen)(LPHACMSTREAM out, HACMDRIVER drv, LPWAVEFORMATEX src, LPWAVEFORMATEX dst,
                                          LPWAVEFILTER filter, DWORD_PTR callback, DWORD_PTR instance, DWORD flags)
{
    dsc c(M_ACM_SOPEN, NULL);
    c.ah_('r', drv);
    ds_arg_format(c, src);
    ds_arg_format(c, dst);
    c.ai(filter != NULL); c.ai(callback != 0); c.ai((long long)instance); c.ax(flags);
    if (c.pre()) {
        if (out)
            *out = (HACMSTREAM)c.rout(0, 0);
        return (MMRESULT)c.rres(MM_FAIL);
    }
    MMRESULT r = acmStreamOpen(out, drv, src, dst, filter, callback, instance, flags);
    c.res(r);
    if (r == 0 && out) {
        ds_handle_add('a', *out);
        c.out_silent(0, (long long)*out);
        c.hword('a', *out);
    }
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_acmStreamClose)(HACMSTREAM s, DWORD flags)
{
    dsc c(M_ACM_SCLOSE, NULL);
    c.ah_('a', s); c.ax(flags);
    if (c.pre())
        return (MMRESULT)c.rres(MM_FAIL);
    MMRESULT r = acmStreamClose(s, flags);
    c.res(r);
    if (r == 0)
        ds_handle_remove('a', s);
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_acmStreamSize)(HACMSTREAM s, DWORD input, LPDWORD output, DWORD flags)
{
    dsc c(M_ACM_SSIZE, NULL);
    c.ah_('a', s); c.ai(input); c.ax(flags);
    if (c.pre()) {
        if (output)
            *output = (DWORD)c.rout(0, 0);
        return (MMRESULT)c.rres(MM_FAIL);
    }
    MMRESULT r = acmStreamSize(s, input, output, flags);
    c.res(r);
    if (r == 0 && output)
        c.out(0, *output);
    return r;
}
// The header: compared by its sizes and flags (its buffers are the caller's); written back without the buffer
// pointers in replay.
static void ds_arg_header(dsc &c, const ACMSTREAMHEADER *h)
{
    if (!h) {
        c.abytes(NULL, 0);
        return;
    }
    c.ai(h->cbStruct); c.ax(h->fdwStatus); c.ai(h->cbSrcLength); c.ai(h->cbDstLength);
}
static void ds_header_back(dsc &c, ACMSTREAMHEADER *h)
{
    if (!h)
        return;
    ACMSTREAMHEADER k;
    if (c.rblob(0, &k, sizeof k) == sizeof k) {
        LPBYTE src = h->pbSrc, dst = h->pbDst;
        DWORD_PTR user = h->dwUser;
        *h = k;
        h->pbSrc = src;
        h->pbDst = dst;
        h->dwUser = user;
    }
}
static void ds_header_out(dsc &c, const ACMSTREAMHEADER *h)
{
    if (!h)
        return;
    c.put(" 0x%lx %lu %lu", h->fdwStatus, h->cbSrcLengthUsed, h->cbDstLengthUsed);
    c.blob(0, h, sizeof *h);
}
extern "C" MMRESULT DS_NAME(ds_shim_acmStreamPrepareHeader)(HACMSTREAM s, LPACMSTREAMHEADER h, DWORD flags)
{
    dsc c(M_ACM_PREP, NULL);
    c.ah_('a', s); ds_arg_header(c, h); c.ax(flags);
    if (c.pre()) {
        ds_header_back(c, h);
        return (MMRESULT)c.rres(MM_FAIL);
    }
    MMRESULT r = acmStreamPrepareHeader(s, h, flags);
    c.res(r);
    if (c.on() || c.mode == 1)
        ds_header_out(c, h);
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_acmStreamConvert)(HACMSTREAM s, LPACMSTREAMHEADER h, DWORD flags)
{
    dsc c(M_ACM_CONVERT, NULL);
    c.ah_('a', s); ds_arg_header(c, h); c.ax(flags);
    if (h)
        c.abytes(h->pbSrc, h->cbSrcLength);     // the source data
    if (c.pre()) {
        ds_header_back(c, h);
        if (h && c.rec())
            c.rblob(1, h->pbDst, h->cbDstLength);
        return (MMRESULT)c.rres(MM_FAIL);
    }
    MMRESULT r = acmStreamConvert(s, h, flags);
    c.res(r);
    if (h && (c.on() || c.mode == 1)) {
        ds_header_out(c, h);
        size_t used = r == 0 ? h->cbDstLengthUsed : 0;
        c.hash_word(h->pbDst, used);
        c.blob(1, h->pbDst, used);
    }
    if (h && r == 0)        // before the log's window too: the blocks count from the stream's opening
        dt_hblocks('a', s, h->pbDst, h->cbDstLengthUsed);
    if (h && r == 0 && dt_any())
        dt_refill_convert(s, h->cbDstLengthUsed);
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_acmStreamUnprepareHeader)(HACMSTREAM s, LPACMSTREAMHEADER h, DWORD flags)
{
    dsc c(M_ACM_UNPREP, NULL);
    c.ah_('a', s); ds_arg_header(c, h); c.ax(flags);
    if (c.pre()) {
        ds_header_back(c, h);
        return (MMRESULT)c.rres(MM_FAIL);
    }
    MMRESULT r = acmStreamUnprepareHeader(s, h, flags);
    c.res(r);
    if (c.on() || c.mode == 1)
        ds_header_out(c, h);
    return r;
}

// ---- mmio ------------------------------------------------------------------------------------------------------------
extern "C" HMMIO DS_NAME(ds_shim_mmioOpenA)(LPSTR path, LPMMIOINFO info, DWORD flags)
{
    dsc c(M_MMIO_OPEN, NULL);
    c.astr(path); c.ai(info != NULL); c.ax(flags);
    if (c.pre())
        return (HMMIO)c.rres(0);
    HMMIO h = mmioOpenA(path, info, flags);
    c.out_silent(0, 0);
    if (c.mode == 1 && c.ri >= 0)
        c.ts->recs[c.ri].result = (long long)h;
    if (h) {
        ds_handle_add('m', h);
        if (c.on())
            c.put(" =");
        c.hword('m', h);
    } else if (c.on()) {
        c.put(" = null");
    }
    return h;
}
extern "C" MMRESULT DS_NAME(ds_shim_mmioClose)(HMMIO h, UINT flags)
{
    dsc c(M_MMIO_CLOSE, NULL);
    c.ah_('m', h); c.ax(flags);
    if (c.pre())
        return (MMRESULT)c.rres(MM_FAIL);
    MMRESULT r = mmioClose(h, flags);
    c.res(r);
    ds_handle_remove('m', h);
    return r;
}
extern "C" LONG DS_NAME(ds_shim_mmioSeek)(HMMIO h, LONG offset, int origin)
{
    dsc c(M_MMIO_SEEK, NULL);
    c.ah_('m', h); c.ai(offset); c.ai(origin);
    if (c.pre())
        return (LONG)c.rres(-1);
    LONG r = mmioSeek(h, offset, origin);
    c.res(r);
    return r;
}
extern "C" LONG DS_NAME(ds_shim_mmioRead)(HMMIO h, HPSTR buf, LONG n)
{
    dsc c(M_MMIO_READ, NULL);
    c.ah_('m', h); c.ai(n);
    if (c.pre()) {
        c.rblob(0, buf, n > 0 ? (size_t)n : 0);
        return (LONG)c.rres(-1);
    }
    LONG r = mmioRead(h, buf, n);
    c.res(r);
    c.hash_word(buf, r > 0 ? r : 0);
    c.blob(0, buf, r > 0 ? r : 0);
    dt_hblocks('m', h, buf, r > 0 ? r : 0);
    return r;
}
static void ds_arg_ck(dsc &c, const MMCKINFO *ck)
{
    if (!ck) {
        c.abytes(NULL, 0);
        return;
    }
    c.ax(ck->ckid); c.ax(ck->fccType); c.ai(ck->cksize); c.ai(ck->dwDataOffset);
}
extern "C" MMRESULT DS_NAME(ds_shim_mmioDescend)(HMMIO h, LPMMCKINFO ck, const MMCKINFO *parent, UINT flags)
{
    dsc c(M_MMIO_DESCEND, NULL);
    c.ah_('m', h); c.ax(flags);
    if (ck) {                   // the chunk asked for (the rest of *ck is output)
        c.ax(flags & MMIO_FINDCHUNK ? ck->ckid : 0);
        c.ax(flags & (MMIO_FINDRIFF | MMIO_FINDLIST) ? ck->fccType : 0);
    }
    ds_arg_ck(c, parent);
    if (c.pre()) {
        c.rblob(0, ck, sizeof(MMCKINFO));
        return (MMRESULT)c.rres(MM_FAIL);
    }
    MMRESULT r = mmioDescend(h, ck, parent, flags);
    c.res(r);
    if (ck) {
        if (c.on())
            c.put(" ->");
        if (c.on() || c.mode == 1) {
            c.put(" 0x%lx %lu %lu", ck->ckid, ck->cksize, ck->dwDataOffset);
            c.blob(0, ck, sizeof(MMCKINFO));
        }
    }
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_mmioAscend)(HMMIO h, LPMMCKINFO ck, UINT flags)
{
    dsc c(M_MMIO_ASCEND, NULL);
    c.ah_('m', h); ds_arg_ck(c, ck); c.ax(flags);
    if (c.pre()) {
        c.rblob(0, ck, sizeof(MMCKINFO));
        return (MMRESULT)c.rres(MM_FAIL);
    }
    MMRESULT r = mmioAscend(h, ck, flags);
    c.res(r);
    c.blob(0, ck, ck ? sizeof(MMCKINFO) : 0);
    return r;
}
// mmio's buffer: GetInfo and Advance hand the caller pointers into it (wav_read reads it byte by byte). Recorded:
// the MMIOINFO and the bytes from pchNext to pchEndRead; compared by offsets from pchBuffer; in replay the pointers
// point into a per-thread copy at the same offsets.
static void ds_arg_info(dsc &c, const MMIOINFO *i)
{
    if (!i) {
        c.abytes(NULL, 0);
        return;
    }
    c.ai(i->pchBuffer ? i->pchNext - i->pchBuffer : -1);
    c.ai(i->pchBuffer ? i->pchEndRead - i->pchBuffer : -1);
}
static void ds_info_out(dsc &c, const MMIOINFO *i, MMRESULT r)
{
    if (!i || r != 0)
        return;
    long long nx = i->pchBuffer ? i->pchNext - i->pchBuffer : 0, er = i->pchBuffer ? i->pchEndRead - i->pchBuffer : 0;
    long long ew = i->pchBuffer ? i->pchEndWrite - i->pchBuffer : 0;
    c.out(0, nx);
    c.out(1, er);
    c.out_silent(2, ew);
    c.out_silent(3, i->pchBuffer != NULL);
    c.hash_word(i->pchNext, i->pchBuffer && er > nx ? (size_t)(er - nx) : 0);
    c.blob(0, i, sizeof(MMIOINFO));
    c.blob(1, i->pchNext, i->pchBuffer && er > nx ? (size_t)(er - nx) : 0);
}
static void ds_info_back(dsc &c, MMIOINFO *i)
{
    ds_rec *rc = c.rec();
    if (!i || !rc || rc->result != 0)
        return;
    c.rblob(0, i, sizeof(MMIOINFO));
    if (!rc->out[3])
        return;
    size_t nx = (size_t)rc->out[0], er = (size_t)rc->out[1], ew = (size_t)rc->out[2];
    size_t size = (er > ew ? er : ew) + 16;
    ds_ts *t = c.ts;
    t->mscratch = (unsigned char *)ds_grow(t->mscratch, &t->capm, size, 1);
    c.rblob(1, t->mscratch + nx, er > nx ? er - nx : 0);
    i->pchBuffer = (HPSTR)t->mscratch;
    i->pchNext = (HPSTR)t->mscratch + nx;
    i->pchEndRead = (HPSTR)t->mscratch + er;
    i->pchEndWrite = (HPSTR)t->mscratch + ew;
}
extern "C" MMRESULT DS_NAME(ds_shim_mmioGetInfo)(HMMIO h, LPMMIOINFO info, UINT flags)
{
    dsc c(M_MMIO_GETINFO, NULL);
    c.ah_('m', h); c.ax(flags);
    if (c.pre()) {
        ds_info_back(c, info);
        return (MMRESULT)c.rres(MM_FAIL);
    }
    MMRESULT r = mmioGetInfo(h, info, flags);
    c.res(r);
    ds_info_out(c, info, r);
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_mmioAdvance)(HMMIO h, LPMMIOINFO info, UINT flags)
{
    dsc c(M_MMIO_ADVANCE, NULL);
    c.ah_('m', h); ds_arg_info(c, info); c.ax(flags);
    if (c.pre()) {
        ds_info_back(c, info);
        return (MMRESULT)c.rres(MM_FAIL);
    }
    MMRESULT r = mmioAdvance(h, info, flags);
    c.res(r);
    ds_info_out(c, info, r);
    if (r == 0 && info && info->pchBuffer && info->pchEndRead > info->pchNext)
        dt_hblocks('m', h, info->pchNext, (size_t)(info->pchEndRead - info->pchNext));
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_mmioSetInfo)(HMMIO h, LPCMMIOINFO info, UINT flags)
{
    dsc c(M_MMIO_SETINFO, NULL);
    c.ah_('m', h); ds_arg_info(c, info); c.ax(flags);
    if (c.pre())
        return (MMRESULT)c.rres(MM_FAIL);
    MMRESULT r = mmioSetInfo(h, info, flags);
    c.res(r);
    return r;
}

// ---- the multimedia timer --------------------------------------------------------------------------------------------
extern "C" MMRESULT DS_NAME(ds_shim_timeSetEvent)(UINT delay, UINT resolution, LPTIMECALLBACK fn, DWORD_PTR user, UINT flags)
{
    dsc c(M_TIME_SET, NULL);
    c.ai(delay); c.ai(resolution); c.ai((long long)user); c.ax(flags);     // not fn: the C++'s and the Rust's differ
    if (c.pre())
        return (MMRESULT)c.rres(0);
    MMRESULT r = timeSetEvent(delay, resolution, fn, user, flags);
    if (c.mode == 1 && c.ri >= 0)
        c.ts->recs[c.ri].result = r;
    if (r) {
        ds_handle_add('t', (const void *)(UINT_PTR)r);
        if (c.on())
            c.put(" =");
        c.hword('t', (const void *)(UINT_PTR)r);
    } else if (c.on()) {
        c.put(" = 0");
    }
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_timeKillEvent)(UINT id)
{
    dsc c(M_TIME_KILL, NULL);
    c.ah_('t', (const void *)(UINT_PTR)id);
    if (c.pre())
        return (MMRESULT)c.rres(MM_FAIL);
    MMRESULT r = timeKillEvent(id);
    c.res(r);
    ds_handle_remove('t', (const void *)(UINT_PTR)id);
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_timeBeginPeriod)(UINT period)
{
    dsc c(M_TIME_BEGIN, NULL);
    c.ai(period);
    if (c.pre())
        return (MMRESULT)c.rres(MM_FAIL);
    MMRESULT r = timeBeginPeriod(period);
    c.res(r);
    return r;
}
extern "C" MMRESULT DS_NAME(ds_shim_timeEndPeriod)(UINT period)
{
    dsc c(M_TIME_END, NULL);
    c.ai(period);
    if (c.pre())
        return (MMRESULT)c.rres(MM_FAIL);
    MMRESULT r = timeEndPeriod(period);
    c.res(r);
    return r;
}

#endif // !RUST_HOST_DS_RETIRED

#endif // DS_SHIMS, not RUST_DS_TRACE_RETIRED
