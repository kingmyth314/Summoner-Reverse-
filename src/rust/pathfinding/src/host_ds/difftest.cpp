// The driver of tools/rust-host_ds-difftest.mjs (round 14 stage 2, ds2, 2026-12-22; src/rust/notes/ds_host.md): the public shims
// (the Rust's, src/rust/pathfinding/src/host_ds.rs) with the C++ host behind them (modern/ds_shims.cpp built with RUST_HOST_DS),
// on this machine's mmio, ACM and DirectSound, out of the game. [Debug] RustHost picks the host (argv), so one exe runs either
// and the two device logs can be compared. No sound is played (no Play call).
//
//   difftest.exe DIR traces host readback fault det seed frames
// det 1: everything on the main thread in an order fixed by the seed (the timer is set and killed, its callback does nothing),
// no Sleep: two runs, of either host, must log the same bytes. det 0: as the stage 1 driver, a timer thread refills a buffer
// while the main thread works (two runs differ by real time; RustTraces=2 still writes two identical files).
// Writes DIR\agent\dstrace.txt (and dstrace.rs.txt with traces 2). Exit 0; 3 when the device could not be opened.
// Mode "fmt" (difftest.exe fmt seed count): the Rust's number words against this C runtime's printf; exit 0 if all agree.
#include "modern/ds_shims.h"
#include "modern/modern.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <math.h>

int exp_repro_frame, exp_repro_epochs;
// the EAX unit's property set (vsdk/unnamed_eax_0x521e40.cpp, not linked here)
static const GUID eax_buffer_props = {0x0306a6a7, 0xb224, 0x11d2, {0x99, 0xe5, 0x00, 0x00, 0xe8, 0xd8, 0xc7, 0x22}};

static char g_dir[MAX_PATH];
static int g_traces, g_host, g_readback, g_fault, g_det;

bool modern_host() { return true; }
extern "C" int modern_rust_traces() { return g_traces; }
extern "C" int modern_rust_host() { return g_host; }
int modern_ini_int(const char *section, const char *key, int def)
{
    if (strcmp(section, "Debug"))
        return def;
    if (!strcmp(key, "DsTrace"))
        return 1;
    if (!strcmp(key, "RustTraces"))
        return g_traces;
    if (!strcmp(key, "RustDsFault"))
        return g_fault;
    if (!strcmp(key, "DsReadBack"))
        return g_readback;
    if (!strcmp(key, "DsTraceBeforeEpoch"))
        return 1;
    return def;
}
void modern_ini_str(const char *section, const char *key, const char *def, char *out, int size)
{
    (void)section;
    (void)key;
    snprintf(out, size, "%s", def);
}
const char *modern_dir() { return g_dir; }
void modern_log(const char *fmt, ...)
{
    va_list a;
    va_start(a, fmt);
    vprintf(fmt, a);
    va_end(a);
    printf("\n");
}

static unsigned long long g_rng;
static unsigned rnd()
{
    g_rng ^= g_rng << 13;
    g_rng ^= g_rng >> 7;
    g_rng ^= g_rng << 17;
    return (unsigned)(g_rng >> 16);
}

// ---- the number words: Rust against the C runtime -------------------------------------------------------------------------
extern "C" int rs_ds_host_fmt(int kind, double f, long long i, char *out, int cap);
static int fmt_test(unsigned seed, int count)
{
    g_rng = 0x9e3779b97f4a7c15ull ^ seed;
    int bad = 0;
    char a[512], b[512];
    for (int k = 0; k < count; k++) {
        unsigned long long bits = ((unsigned long long)rnd() << 48) ^ ((unsigned long long)rnd() << 32) ^ ((unsigned long long)rnd() << 16) ^ rnd();
        float fv;
        switch (k % 8) {
        case 0: { unsigned u = (unsigned)bits; memcpy(&fv, &u, 4); break; }                   // any float, NaN and denormals too
        case 1: fv = (float)((int)(bits % 200001) - 100000) / 100.0f; break;                // game-like coordinates
        case 2: fv = (float)(bits % 1000) / 1000.0f; break;
        case 3: fv = (float)ldexp((double)(bits % 1000000), (int)(bits % 80) - 40); break;
        case 4: { unsigned u = (unsigned)(bits & 0x807fffff); memcpy(&fv, &u, 4); break; } // denormals
        case 5: fv = (bits & 1) ? INFINITY : -INFINITY; break;
        case 6: fv = (float)(long long)(bits % 100000000); break;
        default: fv = (float)((double)(bits % 10) * pow(10.0, (double)((int)(bits % 30) - 15))); break;
        }
        snprintf(a, sizeof a, "%.9g", (double)fv);
        int n = rs_ds_host_fmt(0, (double)fv, 0, b, sizeof b - 1);
        b[n] = 0;
        if (strcmp(a, b)) {
            if (bad++ < 10)
                printf("fmt %%.9g: C \"%s\" Rust \"%s\"\n", a, b);
        }
        long long iv = (long long)bits;
        if (k % 3 == 1)
            iv = (long long)(int)bits;
        if (k % 3 == 2)
            iv = (long long)(bits % 5000) - 2500;
        const char *f[5] = {NULL, "%lld", "0x%llx", "%p", "%016llx"};
        for (int kind = 1; kind <= 4; kind++) {
            if (kind == 3)
                snprintf(a, sizeof a, "%p", (void *)iv);
            else
                snprintf(a, sizeof a, f[kind], iv);
            n = rs_ds_host_fmt(kind, 0, iv, b, sizeof b - 1);
            b[n] = 0;
            if (strcmp(a, b) && bad++ < 10)
                printf("fmt %s: C \"%s\" Rust \"%s\"\n", f[kind], a, b);
        }
    }
    printf("fmt: %d values, %d differences\n", count, bad);
    return bad ? 1 : 0;
}

// ---- a refill (snd_stream_fill_acm's shape): Lock, Convert, copy the converted bytes, Unlock ----------------------------
struct refill {
    void *buf;
    DWORD size;
    HACMSTREAM s;
    ACMSTREAMHEADER h;
    unsigned char src[8192], dst[0x10000];
    DWORD at;
    unsigned long long rng;
};
static refill g_r[2];

static unsigned rnd_of(refill &r)
{
    r.rng ^= r.rng << 13;
    r.rng ^= r.rng >> 7;
    r.rng ^= r.rng << 17;
    return (unsigned)(r.rng >> 16);
}
static void do_refill(refill &r)
{
    if (!r.buf || !r.s)
        return;
    DWORD want = 1024 + rnd_of(r) % 12000;
    void *p1 = NULL, *p2 = NULL;
    DWORD n1 = 0, n2 = 0;
    if (ds_shim_dsb_lock(r.buf, r.at, want, &p1, &n1, &p2, &n2, 0) < 0)
        return;
    DWORD n = 512 + rnd_of(r) % 4096;
    for (DWORD k = 0; k < n; k++)
        r.src[k] = (unsigned char)rnd_of(r);
    r.h.cbSrcLength = n;
    MMRESULT c = ds_shim_acmStreamConvert(r.s, &r.h, ACM_STREAMCONVERTF_BLOCKALIGN);
    DWORD used = c == 0 ? r.h.cbDstLengthUsed : 0, a = used < n1 ? used : n1, b = used - a;
    if (p1 && a)
        memcpy(p1, r.dst, a);
    if (p2 && b)
        memcpy(p2, r.dst + a, b < n2 ? b : n2);
    ds_shim_dsb_unlock(r.buf, p1, n1, p2, n2);
    r.at = (r.at + want) % r.size;
    if (rnd_of(r) % 7 == 0) {
        DWORD play = 0, write = 0;
        ds_shim_dsb_get_current_position(r.buf, &play, &write);
    }
}
static volatile LONG g_timer_on;
static void CALLBACK timer_proc(UINT, UINT, DWORD_PTR, DWORD_PTR, DWORD_PTR)
{
    if (g_timer_on && !g_det)
        do_refill(g_r[0]);
}

static bool open_stream(refill &r, int rate_in, HACMDRIVER drv)
{
    WAVEFORMATEX in = {}, out = {};
    in.wFormatTag = WAVE_FORMAT_PCM;
    in.nChannels = 1;
    in.nSamplesPerSec = rate_in;
    in.wBitsPerSample = 8;
    in.nBlockAlign = 1;
    in.nAvgBytesPerSec = rate_in;
    out = in;
    out.wBitsPerSample = 16;
    out.nBlockAlign = 2;
    out.nAvgBytesPerSec = rate_in * 2;
    if (ds_shim_acmStreamOpen(&r.s, drv, &in, &out, NULL, 0, 0, ACM_STREAMOPENF_NONREALTIME) != 0) {
        r.s = NULL;
        return false;
    }
    DWORD need = 0;
    ds_shim_acmStreamSize(r.s, sizeof r.src, &need, ACM_STREAMSIZEF_SOURCE);
    memset(&r.h, 0, sizeof r.h);
    r.h.cbStruct = sizeof r.h;
    r.h.pbSrc = r.src;
    r.h.cbSrcLength = sizeof r.src;
    r.h.pbDst = r.dst;
    r.h.cbDstLength = sizeof r.dst;
    if (ds_shim_acmStreamPrepareHeader(r.s, &r.h, 0) != 0) {
        ds_shim_acmStreamClose(r.s, 0);
        r.s = NULL;
        return false;
    }
    return true;
}
static void close_stream(refill &r)
{
    if (!r.s)
        return;
    r.h.cbSrcLength = sizeof r.src;
    ds_shim_acmStreamUnprepareHeader(r.s, &r.h, 0);
    ds_shim_acmStreamClose(r.s, 0);
    r.s = NULL;
}

// ---- ACM's drivers, as acm_init does (sndstream) ---------------------------------------------------------------------------
static HACMDRIVERID g_adpcm;
static BOOL CALLBACK enum_cb(HACMDRIVERID id, DWORD_PTR instance, DWORD support)
{
    (void)instance;
    ACMDRIVERDETAILSA dd;
    dd.cbStruct = sizeof dd;
    if (ds_shim_acmDriverDetailsA(id, &dd, 0) != 0)
        strcpy(dd.szShortName, "????");
    DWORD priority = (DWORD)-1;
    ds_shim_acmMetrics((HACMOBJ)id, ACM_METRIC_DRIVER_PRIORITY, &priority);
    if (!_stricmp("MS-ADPCM", dd.szShortName)) {
        g_adpcm = (support & ACMDRIVERDETAILS_SUPPORTF_DISABLED) ? NULL : id;
        return FALSE;
    }
    return TRUE;
}

// ---- a small WAV file for mmio's chunks ------------------------------------------------------------------------------------
static void write_wav(const char *path, unsigned seed)
{
    FILE *f = fopen(path, "wb");
    if (!f)
        return;
    unsigned n = 40000 + seed % 1000;
    unsigned riff = 4 + 8 + 16 + 8 + 12 + 8 + n;
    fwrite("RIFF", 1, 4, f);
    fwrite(&riff, 4, 1, f);
    fwrite("WAVE", 1, 4, f);
    fwrite("fmt ", 1, 4, f);
    unsigned v = 16;
    fwrite(&v, 4, 1, f);
    WAVEFORMATEX w = {};
    w.wFormatTag = WAVE_FORMAT_PCM;
    w.nChannels = 1;
    w.nSamplesPerSec = 22050;
    w.wBitsPerSample = 16;
    w.nBlockAlign = 2;
    w.nAvgBytesPerSec = 44100;
    fwrite(&w, 16, 1, f);
    fwrite("LIST", 1, 4, f);
    v = 12;
    fwrite(&v, 4, 1, f);
    fwrite("INFOabcdefgh", 1, 12, f);
    fwrite("data", 1, 4, f);
    fwrite(&n, 4, 1, f);
    for (unsigned k = 0; k < n; k++)
        fputc(rnd() & 255, f);
    fclose(f);
}
static void read_wav(const char *path)
{
    HMMIO m = ds_shim_mmioOpenA((LPSTR)path, NULL, MMIO_READ | MMIO_ALLOCBUF);
    if (!m)
        return;
    MMCKINFO riff = {}, ck = {};
    riff.fccType = mmioFOURCC('W', 'A', 'V', 'E');
    if (ds_shim_mmioDescend(m, &riff, NULL, MMIO_FINDRIFF) == 0) {
        ck.ckid = mmioFOURCC('f', 'm', 't', ' ');
        if (ds_shim_mmioDescend(m, &ck, &riff, MMIO_FINDCHUNK) == 0) {
            char fmt[16];
            ds_shim_mmioRead(m, fmt, sizeof fmt);
            ds_shim_mmioAscend(m, &ck, 0);
        }
        ck.ckid = mmioFOURCC('d', 'a', 't', 'a');
        if (ds_shim_mmioDescend(m, &ck, &riff, MMIO_FINDCHUNK) == 0) {
            MMIOINFO info;
            for (int k = 0; k < 6 && ds_shim_mmioGetInfo(m, &info, 0) == 0; k++) {
                while (info.pchNext < info.pchEndRead && (rnd() & 7))
                    info.pchNext++;
                if (ds_shim_mmioAdvance(m, &info, MMIO_READ) != 0)
                    break;
                ds_shim_mmioSetInfo(m, &info, 0);
            }
            ds_shim_mmioAscend(m, &ck, 0);
        }
    }
    ds_shim_mmioClose(m, 0);
}

// ---- the 3D interfaces and the property set ---------------------------------------------------------------------------------
static void three_d(IDirectSound *ds)
{
    WAVEFORMATEX fmt = {};
    fmt.wFormatTag = WAVE_FORMAT_PCM;
    fmt.nChannels = 2;
    fmt.nSamplesPerSec = 22050;
    fmt.wBitsPerSample = 16;
    fmt.nBlockAlign = 4;
    fmt.nAvgBytesPerSec = 88200;
    DSBUFFERDESC pd = {};
    pd.dwSize = sizeof pd;
    pd.dwFlags = DSBCAPS_PRIMARYBUFFER | DSBCAPS_CTRL3D | DSBCAPS_CTRLVOLUME;
    void *prim = NULL;
    if (ds_shim_ds_create_sound_buffer(ds, &pd, &prim, NULL) >= 0 && prim) {
        ds_shim_dsb_set_format(prim, &fmt);
        DSBCAPS caps = {};
        caps.dwSize = sizeof caps;
        ds_shim_dsb_get_caps(prim, &caps);
        void *lis = NULL;
        if (ds_shim_query_interface(prim, &IID_IDirectSound3DListener, &lis) >= 0 && lis) {
            for (int k = 0; k < 6; k++) {
                float a = (float)(rnd() % 20000) / 7.0f - 1400.0f, b = (float)(rnd() % 1000) / 1000.0f;
                ds_shim_ds3dl_set_position(lis, a, b, -a, 1 /* deferred */);
                ds_shim_ds3dl_set_velocity(lis, b, 0, a / 100, 1);
                ds_shim_ds3dl_set_orientation(lis, 0, 0, 1, 0, 1, 0, 1);
                ds_shim_ds3dl_set_doppler_factor(lis, b * 3, 1);
                ds_shim_ds3dl_set_rolloff_factor(lis, b * 2, 1);
                ds_shim_ds3dl_commit_deferred_settings(lis);
            }
            ds_shim_release(lis);
        }
        ds_shim_release(prim);
    }
    fmt.nChannels = 1;
    fmt.nBlockAlign = 2;
    fmt.nAvgBytesPerSec = 44100;
    DSBUFFERDESC d = {};
    d.dwSize = sizeof d;
    d.dwFlags = DSBCAPS_CTRL3D | DSBCAPS_CTRLVOLUME | 0x20 /* CTRLFREQUENCY */ | DSBCAPS_MUTE3DATMAXDISTANCE | 0x00008000;
    d.dwBufferBytes = 0x8000;
    d.lpwfxFormat = &fmt;
    void *b = NULL;
    if (ds_shim_ds_create_sound_buffer(ds, &d, &b, NULL) >= 0 && b) {
        void *dup = NULL;
        ds_shim_ds_duplicate_sound_buffer(ds, b, &dup);
        void *p = NULL;
        if (ds_shim_query_interface(b, &IID_IDirectSound3DBuffer, &p) >= 0 && p) {
            for (int k = 0; k < 6; k++) {
                float a = (float)(rnd() % 20000) / 3.0f - 3000.0f;
                ds_shim_ds3db_set_position(p, a, a / 2, -a, 0);
                ds_shim_ds3db_set_velocity(p, 0, a / 50, 0, 0);
                ds_shim_ds3db_set_min_distance(p, 1.0f + (float)(rnd() % 100), 0);
                ds_shim_ds3db_set_max_distance(p, 1000.0f + (float)(rnd() % 10000), 0);
                ds_shim_ds3db_set_mode(p, k & 1 ? 2 /* DISABLE */ : 0, 0);
            }
            void *ks = NULL;
            if (ds_shim_query_interface(p, &IID_IKsPropertySet, &ks) >= 0 && ks) {
                ULONG sup = 0, ret = 0;
                ds_shim_ksps_query_support(ks, &eax_buffer_props, DSPROPERTY_EAXBUFFER_ROOM, &sup);
                int room = -(int)(rnd() % 1000), back = 0;
                ds_shim_ksps_set(ks, &eax_buffer_props, DSPROPERTY_EAXBUFFER_ROOM, NULL, 0, &room, sizeof room);
                ds_shim_ksps_get(ks, &eax_buffer_props, DSPROPERTY_EAXBUFFER_ROOM, NULL, 0, &back, sizeof back, &ret);
                ds_shim_release(ks);
            }
            ds_shim_release(p);
        }
        DWORD freq = 0, status = 0;
        ds_shim_dsb_set_frequency(b, 11025 + rnd() % 20000);
        ds_shim_dsb_get_frequency(b, &freq);
        ds_shim_dsb_get_status(b, &status);
        ds_shim_dsb_set_volume(b, -(LONG)(rnd() % 5000));
        // an interface the shims do not wrap, and a slot they do not shim (Restore)
        void *unk = NULL;
        if (ds_shim_query_interface(b, &IID_IUnknown, &unk) >= 0 && unk)
            ((IUnknown *)unk)->Release();
        typedef HRESULT (*slot_fn)(void *);
        ((slot_fn)(*(void ***)b)[20])(b);
        ds_shim_add_ref(b);
        ds_shim_release(b);
        if (dup)
            ds_shim_release(dup);
        ds_shim_release(b);
    }
}

int main(int argc, char **argv)
{
    if (argc >= 4 && !strcmp(argv[1], "fmt"))
        return fmt_test((unsigned)strtoul(argv[2], NULL, 10), atoi(argv[3]));
    if (argc < 9) {
        fprintf(stderr, "usage: difftest DIR traces host readback fault det seed frames | difftest fmt seed count\n");
        return 2;
    }
    snprintf(g_dir, sizeof g_dir, "%s", argv[1]);
    g_traces = atoi(argv[2]);
    g_host = atoi(argv[3]);
    g_readback = atoi(argv[4]);
    g_fault = atoi(argv[5]);
    g_det = atoi(argv[6]);
    unsigned seed = (unsigned)strtoul(argv[7], NULL, 10);
    int frames = atoi(argv[8]);
    g_rng = 0x9e3779b97f4a7c15ull ^ seed;
    g_r[0].rng = 0x1234567ull + seed;
    g_r[1].rng = 0x7654321ull + seed * 3;

    char data[MAX_PATH], wav[MAX_PATH];
    snprintf(data, sizeof data, "%s\\ds-difftest-data.bin", g_dir);
    snprintf(wav, sizeof wav, "%s\\ds difftest wave.wav", g_dir);     // a space: astr writes it as '_'
    FILE *f = fopen(data, "wb");
    if (!f)
        return 2;
    for (int k = 0; k < 900000; k++)
        fputc(rnd() & 255, f);
    fclose(f);
    write_wav(wav, seed);

    if ((int)ds_shim_acmGetVersion() >= 0x3320000 && ds_shim_acmDriverEnum(enum_cb, 0, ACM_DRIVERENUMF_DISABLED) == 0 && g_adpcm) {
        HACMDRIVER drv = NULL;
        if (ds_shim_acmDriverOpen(&drv, g_adpcm, 0) == 0) {
            ds_shim_acmDriverPriority(g_adpcm, 0, 0);
            ds_shim_acmDriverClose(drv, 0);
        }
    }

    int rc = 0;
    HWND wnd = CreateWindowExA(0, "STATIC", "ds-difftest", 0, 0, 0, 16, 16, NULL, NULL, GetModuleHandleA(NULL), NULL);
    IDirectSound *ds = NULL;
    if (ds_shim_DirectSoundCreate(NULL, &ds, NULL) >= 0 && ds) {
        ds_shim_ds_set_cooperative_level(ds, wnd, 2 /* DSSCL_PRIORITY */);
        WAVEFORMATEX fmt = {};
        fmt.wFormatTag = WAVE_FORMAT_PCM;
        fmt.nChannels = 1;
        fmt.nSamplesPerSec = 22050;
        fmt.wBitsPerSample = 16;
        fmt.nBlockAlign = 2;
        fmt.nAvgBytesPerSec = 44100;
        for (int k = 0; k < 2; k++) {
            DSBUFFERDESC d = {};
            d.dwSize = sizeof d;
            d.dwFlags = DSBCAPS_CTRLVOLUME | DSBCAPS_CTRLPAN | 0x00008000 /* GLOBALFOCUS */ | 0x00010000 /* GETCURRENTPOSITION2 */;
            d.dwBufferBytes = k ? 0x20000 : 0x2c000;
            d.lpwfxFormat = &fmt;
            void *b = NULL;
            if (ds_shim_ds_create_sound_buffer(ds, &d, &b, NULL) >= 0) {
                g_r[k].buf = b;
                g_r[k].size = d.dwBufferBytes;
            }
        }
        three_d(ds);
    } else {
        rc = 3;
    }
    IDirectSound *eax = NULL;
    if (ds_shim_EAXDirectSoundCreate(NULL, &eax, NULL) >= 0 && eax)
        ds_shim_release(eax);
    open_stream(g_r[0], 22050, NULL);
    open_stream(g_r[1], 11025, NULL);

    HMMIO m = ds_shim_mmioOpenA(data, NULL, MMIO_READ | MMIO_ALLOCBUF);
    HMMIO m2 = NULL;
    static char rbuf[70000];
    ds_shim_timeBeginPeriod(1);
    MMRESULT t = ds_shim_timeSetEvent(2, 1, timer_proc, 0, TIME_PERIODIC);
    InterlockedExchange(&g_timer_on, 1);

    for (int e = 0; e < 3; e++) {
        exp_repro_epochs = e;
        if (e == 1)
            read_wav(wav);
        for (exp_repro_frame = 0; exp_repro_frame < frames; exp_repro_frame++) {
            unsigned what = rnd() % 11;
            if (what < 3 && m) {
                LONG n = 1 + rnd() % 60000;
                if (ds_shim_mmioRead(m, rbuf, n) < n)
                    ds_shim_mmioSeek(m, 0, SEEK_SET);
            } else if (what == 3 && m) {
                MMIOINFO info;
                if (ds_shim_mmioGetInfo(m, &info, 0) == 0) {
                    if (ds_shim_mmioAdvance(m, &info, MMIO_READ) == 0)
                        ds_shim_mmioSetInfo(m, &info, 0);
                }
            } else if (what < 6) {
                do_refill(g_r[1]);
                if (g_det)
                    do_refill(g_r[0]);
            } else if (what == 6 && g_r[1].buf) {
                ds_shim_dsb_set_volume(g_r[1].buf, -(LONG)(rnd() % 3000));
                ds_shim_dsb_set_pan(g_r[1].buf, (LONG)(rnd() % 2001) - 1000);
            } else if (what == 7) {
                if (m2) {
                    ds_shim_mmioClose(m2, 0);
                    m2 = NULL;
                } else {
                    m2 = ds_shim_mmioOpenA(data, NULL, MMIO_READ);
                    if (m2) {
                        ds_shim_mmioSeek(m2, (LONG)(rnd() % 500000), SEEK_SET);
                        ds_shim_mmioRead(m2, rbuf, (LONG)(rnd() % 70000));
                        ds_shim_mmioSeek(m2, -(LONG)(rnd() % 1000), SEEK_CUR);
                        ds_shim_mmioRead(m2, rbuf, (LONG)(rnd() % 7000));
                    }
                }
                if (rnd() % 8 == 0) {
                    close_stream(g_r[1]);
                    open_stream(g_r[1], rnd() % 2 ? 11025 : 22050, NULL);
                }
            } else if (what == 8 && g_r[0].buf) {
                DWORD st = 0;
                ds_shim_dsb_get_status(g_r[0].buf, &st);
            }
            ds_trace_frame();
            if (!g_det && rnd() % 4 == 0)
                Sleep(1);
        }
    }

    InterlockedExchange(&g_timer_on, 0);
    if (t)
        ds_shim_timeKillEvent(t);
    ds_shim_timeEndPeriod(1);
    Sleep(20);
    close_stream(g_r[0]);
    close_stream(g_r[1]);
    if (m2)
        ds_shim_mmioClose(m2, 0);
    if (m)
        ds_shim_mmioClose(m, 0);
    for (int k = 0; k < 2; k++)
        if (g_r[k].buf)
            ds_shim_release(g_r[k].buf);
    if (ds)
        ds_shim_release(ds);
    ds_shim_CoUninitialize();
    ds_trace_frame();
    DeleteFileA(data);
    DeleteFileA(wav);
    return rc;
}
