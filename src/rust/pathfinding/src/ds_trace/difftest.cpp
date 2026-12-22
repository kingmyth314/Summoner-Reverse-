// The driver of tools/rust-ds_trace-difftest.mjs (round 14 stage 1, 2026-12-22; src/rust/notes/ds_trace.md, "Round 14"): the
// real shims (modern/ds_shims.cpp, built with RUST_DS_TRACE) on the real mmio, ACM and DirectSound of this machine, out of
// the game, with both writers of [Debug] RustTraces. The host's settings are stubs here (argv); the frames and epochs are
// this program's. A multimedia-timer thread refills one sound buffer from one ACM stream while the main thread reads an
// mmio file (plain and buffered), refills a second buffer from a second stream, sets volumes and pans, opens and closes
// handles, and ends frames and epochs, as the game's sound units do. No sound is played (no Play call).
//
//   difftest.exe DIR traces fault last before_epoch seed frames
// Writes DIR\agent\dstrace.txt (traces 0 or 2: the C++; 1: the Rust) and DIR\agent\dstrace.rs.txt (traces 2: the Rust);
// the host log (stdout) names each writer's file. Exit code 0; 3 when the
// device could not be opened (the mmio and ACM parts still ran).
#include "modern/ds_shims.h"
#include "modern/modern.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>

int exp_repro_frame, exp_repro_epochs;

static char g_dir[MAX_PATH];
static int g_traces, g_fault, g_last, g_before;

bool modern_host() { return true; }
extern "C" int modern_rust_traces() { return g_traces; }
int modern_ini_int(const char *section, const char *key, int def)
{
    if (strcmp(section, "Debug"))
        return def;
    if (!strcmp(key, "DsTrace"))
        return 1;
    if (!strcmp(key, "RustTraces"))
        return g_traces;
    if (!strcmp(key, "RustDsTraceFault"))
        return g_fault;
    if (!strcmp(key, "DsTraceLast"))
        return g_last;
    if (!strcmp(key, "DsTraceBeforeEpoch"))
        return g_before;
    return def;
}
void modern_ini_str(const char *section, const char *key, const char *def, char *out, int size)
{
    (void)section;
    (void)key;
    snprintf(out, size, "%s", def);
}
const char *modern_dir() { return g_dir; }
void modern_log(const char *fmt, ...)      // to stdout: the test reads which writer opened which file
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
    if (g_timer_on)
        do_refill(g_r[0]);
}

static bool open_stream(refill &r, int rate_in)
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
    if (ds_shim_acmStreamOpen(&r.s, NULL, &in, &out, NULL, 0, 0, ACM_STREAMOPENF_NONREALTIME) != 0) {
        r.s = NULL;
        return false;
    }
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

int main(int argc, char **argv)
{
    if (argc < 8) {
        fprintf(stderr, "usage: difftest DIR traces fault last before_epoch seed frames\n");
        return 2;
    }
    snprintf(g_dir, sizeof g_dir, "%s", argv[1]);
    g_traces = atoi(argv[2]);
    g_fault = atoi(argv[3]);
    g_last = atoi(argv[4]);
    g_before = atoi(argv[5]);
    unsigned seed = (unsigned)strtoul(argv[6], NULL, 10);
    int frames = atoi(argv[7]);
    g_rng = 0x9e3779b97f4a7c15ull ^ seed;
    g_r[0].rng = 0x1234567ull + seed;
    g_r[1].rng = 0x7654321ull + seed * 3;

    // a data file for mmio: random bytes
    char data[MAX_PATH];
    snprintf(data, sizeof data, "%s\\ds-difftest-data.bin", g_dir);
    FILE *f = fopen(data, "wb");
    if (!f)
        return 2;
    for (int k = 0; k < 900000; k++)
        fputc(rnd() & 255, f);
    fclose(f);

    ds_shim_acmGetVersion();            // the log opens here, before the first epoch

    // the device: a hidden window for the cooperative level, two secondary buffers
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
    } else {
        rc = 3;
    }
    open_stream(g_r[0], 22050);
    open_stream(g_r[1], 11025);

    HMMIO m = ds_shim_mmioOpenA(data, NULL, MMIO_READ | MMIO_ALLOCBUF);
    HMMIO m2 = NULL;
    static char rbuf[70000];
    ds_shim_timeBeginPeriod(1);
    MMRESULT t = ds_shim_timeSetEvent(2, 1, timer_proc, 0, TIME_PERIODIC);
    InterlockedExchange(&g_timer_on, 1);

    for (int e = 0; e < 3; e++) {
        exp_repro_epochs = e;           // 0: before the first save load
        for (exp_repro_frame = 0; exp_repro_frame < frames; exp_repro_frame++) {
            unsigned what = rnd() % 10;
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
            } else if (what == 6 && g_r[1].buf) {
                ds_shim_dsb_set_volume(g_r[1].buf, -(LONG)(rnd() % 3000));
                ds_shim_dsb_set_pan(g_r[1].buf, (LONG)(rnd() % 2001) - 1000);
            } else if (what == 7) {
                // a second mmio file opened and closed (the ids go on counting), a stream reopened now and then
                if (m2) {
                    ds_shim_mmioClose(m2, 0);
                    m2 = NULL;
                } else {
                    m2 = ds_shim_mmioOpenA(data, NULL, MMIO_READ);
                    if (m2) {
                        ds_shim_mmioSeek(m2, (LONG)(rnd() % 500000), SEEK_SET);
                        ds_shim_mmioRead(m2, rbuf, (LONG)(rnd() % 70000));
                    }
                }
                if (rnd() % 8 == 0) {
                    close_stream(g_r[1]);
                    open_stream(g_r[1], rnd() % 2 ? 11025 : 22050);
                }
            }
            ds_trace_frame();
            if (rnd() % 4 == 0)
                Sleep(1);       // lets the timer thread in between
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
    ds_trace_frame();
    DeleteFileA(data);
    return rc;
}
