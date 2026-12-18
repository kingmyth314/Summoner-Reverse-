// The differential test of the Rust port's module ds_layer (round 9, 2026-12-17; src/rust/notes/ds_layer.md), built and
// run by tools/rust-ds_layer-difftest.mjs. Not original code. No game files, no sound device.
//
// The check build's arrangement out of the game: the two units compiled with RUST_DS_LAYER and RUST_DS_LAYER_CHECK
// (their bodies cpp_*, their calls out of the module through the glue's recorders), the glue modern/rust_ds_layer.cpp
// in check mode (every public name runs the C++ first with the device and the world recorded, then the Rust in replay,
// and compares results, the units' data, the device calls and the world calls), helper_sound's shims
// (modern/ds_shims.cpp: the proxies and their recorder), and the Rust module. This file stands in for the device (fake
// DirectSound objects under the proxies, with failure knobs: every method can fail, Release can report an error, a
// buffer can stop by itself), for sndstream (wav_* / acm_* / snd_stream_*, with failures, short reads, ADPCM / PCM /
// other formats, sizes past 2^24), for the EAX unit (eax_*), the real-time timer, mmioSeek and exp_log, and drives
// random calls of the 62 public names, so that the error paths the game never takes are taken.
//
// argv: cases seed. Output (stdout): the glue's report lines at exit ("rust ds_layer: at exit: ...") and every
// "differs" line.
#include <windows.h>
#include <mmsystem.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <stdarg.h>
#include "vsdk/snd/ds.h"
#include "vsdk/snd/snd.h"
#include "vsdk/snd/unnamed_sndstream_0x566560.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "experimental/experimental.h"
#include "engine/rust/ds_layer_rust.h"
#include "modern/modern.h"
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"

// ---- Random ------------------------------------------------------------------------------------------------------------
static unsigned long long rng = 88172645463325252ull;
static unsigned rnd()
{
    rng ^= rng << 13;
    rng ^= rng >> 7;
    rng ^= rng << 17;
    return (unsigned)(rng >> 16);
}
static int pick(int n) { return (int)(rnd() % (unsigned)n); }
static bool chance(int pct) { return pick(100) < pct; }
static float rnd_float()
{
    switch (pick(12)) {
    case 0: return 0.0f;
    case 1: return -0.0f;
    case 2: return NAN;
    case 3: return 1.0f;
    case 4: { unsigned u = rnd() << 16 ^ rnd(); float f; memcpy(&f, &u, 4); return f; }
    case 5: return -(float)pick(1000) / 100.0f;
    case 6: return 1.0e10f;
    case 7: case 8: return (float)(1 + pick(4)) / 4.0f;   // (fade steps that end on 0.0 exactly)
    default: return (float)pick(12000) / 10000.0f - 0.05f;
    }
}
static int fail_pct = 5;   // the device's and the world's failure rate (varied per run)
static bool fails() { return chance(fail_pct); }

// ---- The host stand-ins ------------------------------------------------------------------------------------------------
void exp_log(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    vprintf(fmt, ap);
    va_end(ap);
    printf("\n");
}
// helper_sound's shims read their settings (DsTrace off here) and the trace frame
bool modern_host() { return true; }
int modern_ini_int(const char *, const char *, int def) { return def; }
void modern_ini_str(const char *, const char *, const char *def, char *out, int size) { snprintf(out, size, "%s", def ? def : ""); }
const char *modern_dir() { return "."; }
void modern_log(const char *, ...) {}
int exp_repro_frame, exp_repro_epochs;

static int fake_now = 1000;
RealtimeTimer::RealtimeTimer() { value = -1; }
void RealtimeTimer::SetTimeout(int ms) { value = fake_now + ms; }
bool RealtimeTimer::elapsed() { return value >= 0 && fake_now >= value; }

// ---- The fake device (under helper_sound's proxies) -------------------------------------------------------------------
static const GUID G_3DBUF = { 0x279afa86, 0x4981, 0x11ce, { 0xa5, 0x21, 0x00, 0x20, 0xaf, 0x0b, 0xe5, 0x60 } };
static const GUID G_LISTENER = { 0x279afa84, 0x4981, 0x11ce, { 0xa5, 0x21, 0x00, 0x20, 0xaf, 0x0b, 0xe5, 0x60 } };
static const GUID G_KS = { 0x31efac30, 0x515c, 0x11d0, { 0xa9, 0xaa, 0x00, 0xaa, 0x00, 0x61, 0xbe, 0x93 } };
static int force_fail_csb;   // the next CreateSoundBuffer fails (ds_init's primary buffer: the C2 retry)
static HRESULT fhr() { return fails() ? (HRESULT)(0x88780000u | (unsigned)pick(0xb0)) : 0; }

struct FakeKs : IKsPropertySet {
    HRESULT __stdcall QueryInterface(const GUID &, void **out) override { *out = NULL; return E_NOINTERFACE; }
    ULONG __stdcall AddRef() override { return 1; }
    ULONG __stdcall Release() override { return fails() ? 0x80000000u : 0; }
    HRESULT __stdcall Get(const GUID &, ULONG, void *, ULONG, void *, ULONG, ULONG *ret) override { if (ret) *ret = 0; return fhr(); }
    HRESULT __stdcall Set(const GUID &, ULONG, void *, ULONG, void *, ULONG) override { return fhr(); }
    HRESULT __stdcall QuerySupport(const GUID &, ULONG, ULONG *support) override { HRESULT h = fhr(); if (!h) *support = (ULONG)pick(4); return h; }
};
struct Fake3D : IDirectSound3DBuffer {
    HRESULT __stdcall QueryInterface(REFIID iid, void **out) override
    {
        if (!memcmp(&iid, &G_KS, sizeof(GUID)) && !fails()) { *out = new FakeKs; return 0; }
        *out = NULL;   // (COM: a failed QueryInterface writes NULL)
        return E_NOINTERFACE;
    }
    ULONG __stdcall AddRef() override { return 1; }
    ULONG __stdcall Release() override { return fails() ? 0x80000000u : 0; }
    HRESULT __stdcall GetAllParameters(void *) override { return 0; }
    HRESULT __stdcall GetConeAngles(DWORD *, DWORD *) override { return 0; }
    HRESULT __stdcall GetConeOrientation(void *) override { return 0; }
    HRESULT __stdcall GetConeOutsideVolume(LONG *) override { return 0; }
    HRESULT __stdcall GetMaxDistance(float *) override { return 0; }
    HRESULT __stdcall GetMinDistance(float *) override { return 0; }
    HRESULT __stdcall GetMode(DWORD *) override { return 0; }
    HRESULT __stdcall GetPosition(void *) override { return 0; }
    HRESULT __stdcall GetVelocity(void *) override { return 0; }
    HRESULT __stdcall SetAllParameters(const void *, DWORD) override { return fhr(); }
    HRESULT __stdcall SetConeAngles(DWORD, DWORD, DWORD) override { return fhr(); }
    HRESULT __stdcall SetConeOrientation(float, float, float, DWORD) override { return fhr(); }
    HRESULT __stdcall SetConeOutsideVolume(LONG, DWORD) override { return fhr(); }
    HRESULT __stdcall SetMaxDistance(float, DWORD) override { return fhr(); }
    HRESULT __stdcall SetMinDistance(float, DWORD) override { return fhr(); }
    HRESULT __stdcall SetMode(DWORD, DWORD) override { return fhr(); }
    HRESULT __stdcall SetPosition(float, float, float, DWORD) override { return fhr(); }
    HRESULT __stdcall SetVelocity(float, float, float, DWORD) override { return fhr(); }
};
struct FakeListener : IDirectSound3DListener {
    HRESULT __stdcall QueryInterface(REFIID, void **out) override { *out = NULL; return E_NOINTERFACE; }
    ULONG __stdcall AddRef() override { return 1; }
    ULONG __stdcall Release() override { return 0; }
    HRESULT __stdcall GetAllParameters(void *) override { return 0; }
    HRESULT __stdcall GetDistanceFactor(float *) override { return 0; }
    HRESULT __stdcall GetDopplerFactor(float *) override { return 0; }
    HRESULT __stdcall GetOrientation(void *, void *) override { return 0; }
    HRESULT __stdcall GetPosition(void *) override { return 0; }
    HRESULT __stdcall GetRolloffFactor(float *) override { return 0; }
    HRESULT __stdcall GetVelocity(void *) override { return 0; }
    HRESULT __stdcall SetAllParameters(const void *, DWORD) override { return fhr(); }
    HRESULT __stdcall SetDistanceFactor(float, DWORD) override { return fhr(); }
    HRESULT __stdcall SetDopplerFactor(float, DWORD) override { return fhr(); }
    HRESULT __stdcall SetOrientation(float, float, float, float, float, float, DWORD) override { return fhr(); }
    HRESULT __stdcall SetPosition(float, float, float, DWORD) override { return fhr(); }
    HRESULT __stdcall SetRolloffFactor(float, DWORD) override { return fhr(); }
    HRESULT __stdcall SetVelocity(float, float, float, DWORD) override { return fhr(); }
    HRESULT __stdcall CommitDeferredSettings() override { return fhr(); }
};
struct FakeBuf : IDirectSoundBuffer {
    DWORD flags, bytes, status = 0, freq = 22050;
    unsigned char *mem;
    explicit FakeBuf(DWORD f, DWORD b) : flags(f), bytes(b) { mem = (unsigned char *)calloc(b ? b : 1, 1); }
    HRESULT __stdcall QueryInterface(REFIID iid, void **out) override
    {
        if (!memcmp(&iid, &G_3DBUF, sizeof(GUID)) && !fails()) { *out = new Fake3D; return 0; }
        if (!memcmp(&iid, &G_LISTENER, sizeof(GUID)) && !fails()) { *out = new FakeListener; return 0; }
        if (!memcmp(&iid, &G_KS, sizeof(GUID)) && !fails()) { *out = new FakeKs; return 0; }
        *out = NULL;
        return E_NOINTERFACE;
    }
    ULONG __stdcall AddRef() override { return 1; }
    ULONG __stdcall Release() override { return fails() ? 0x80000000u : 0; }   // never freed: proxies may still point here
    HRESULT __stdcall GetCaps(DSBCAPS *caps) override { HRESULT h = fhr(); if (!h) { caps->dwFlags = flags; caps->dwBufferBytes = bytes; } return h; }
    HRESULT __stdcall GetCurrentPosition(DWORD *p, DWORD *w) override { if (p) *p = 0; if (w) *w = 0; return fhr(); }
    HRESULT __stdcall GetFormat(WAVEFORMATEX *, DWORD, DWORD *) override { return 0; }
    HRESULT __stdcall GetVolume(LONG *) override { return 0; }
    HRESULT __stdcall GetPan(LONG *) override { return 0; }
    HRESULT __stdcall GetFrequency(DWORD *f) override { HRESULT h = fhr(); if (!h) *f = freq; return h; }
    HRESULT __stdcall GetStatus(DWORD *s) override
    {
        if (status && chance(8))
            status = 0;                     // the sound ended by itself
        HRESULT h = fhr();
        if (!h)   // (a failing device writes no out value: the shims replay none then)
            *s = status | (chance(10) ? 0x4 : 0);
        return h;
    }
    HRESULT __stdcall Initialize(void *, const DSBUFFERDESC *) override { return 0; }
    HRESULT __stdcall Lock(DWORD off, DWORD n, void **p1, DWORD *n1, void **p2, DWORD *n2, DWORD) override
    {
        if (fails())
            return (HRESULT)0x88780096;
        DWORD k = n <= bytes ? n : bytes;
        *p1 = mem + (off < bytes ? off : 0);
        *n1 = k;
        if (p2) *p2 = NULL;
        if (n2) *n2 = 0;
        return 0;
    }
    HRESULT __stdcall Play(DWORD, DWORD, DWORD) override { HRESULT h = fhr(); if (!h) status = 1; return h; }
    HRESULT __stdcall SetCurrentPosition(DWORD) override { return 0; }
    HRESULT __stdcall SetFormat(const WAVEFORMATEX *) override { return fhr(); }
    HRESULT __stdcall SetVolume(LONG) override { return fhr(); }
    HRESULT __stdcall SetPan(LONG) override { return fhr(); }
    HRESULT __stdcall SetFrequency(DWORD f) override { freq = f; return fhr(); }
    HRESULT __stdcall Stop() override { status = 0; return fhr(); }
    HRESULT __stdcall Unlock(void *, DWORD, void *, DWORD) override { return fhr(); }
    HRESULT __stdcall Restore() override { return 0; }
};
struct FakeDS : IDirectSound {
    HRESULT __stdcall QueryInterface(REFIID, void **out) override { *out = NULL; return E_NOINTERFACE; }
    ULONG __stdcall AddRef() override { return 1; }
    ULONG __stdcall Release() override { return 0; }
    HRESULT __stdcall CreateSoundBuffer(const DSBUFFERDESC *d, IDirectSoundBuffer **out, IUnknown *) override
    {
        // (no failure for a 3D sound buffer: ds_create_buffer then asks the NULL buffer for its 3D interface, a crash of
        // the original too: notes, "Found on the way")
        if (force_fail_csb > 0 || (d->dwFlags != 0x200d2 && fails())) {
            force_fail_csb--;
            if (chance(50)) *out = NULL;
            return (HRESULT)0x8007000e;
        }
        // success with no buffer: only for the stream buffer (0xc8), whose caller tests it (ds_load_buffer_acm does not)
        *out = d->dwFlags == 0xc8 && chance(3) ? NULL : new FakeBuf(d->dwFlags, d->dwBufferBytes > (1u << 22) ? 1u << 22 : d->dwBufferBytes);
        return 0;
    }
    HRESULT __stdcall GetCaps(void *) override { return 0; }
    HRESULT __stdcall DuplicateSoundBuffer(IDirectSoundBuffer *src, IDirectSoundBuffer **out) override
    {
        if (fails() || !src)
            return (HRESULT)0x8878000a;
        DSBCAPS c = {};
        c.dwSize = sizeof c;
        src->GetCaps(&c);
        *out = new FakeBuf(c.dwFlags, 64);
        return 0;
    }
    HRESULT __stdcall SetCooperativeLevel(HWND, DWORD) override { return fhr(); }
    HRESULT __stdcall Compact() override { return 0; }
    HRESULT __stdcall GetSpeakerConfig(DWORD *) override { return 0; }
    HRESULT __stdcall SetSpeakerConfig(DWORD) override { return 0; }
    HRESULT __stdcall Initialize(const GUID *) override { return 0; }
};
extern "C" HRESULT __stdcall DirectSoundCreate(const GUID *, IDirectSound **out, IUnknown *)
{
    if (fails())
        return (HRESULT)0x88780078;
    *out = new FakeDS;
    return 0;
}
extern "C" HRESULT __stdcall EAXDirectSoundCreate(const GUID *g, IDirectSound **out, IUnknown *o) { return DirectSoundCreate(g, out, o); }
extern "C" void __stdcall CoUninitialize() {}

// mmioSeek (ds_stream_read_chunk's, through the shim): the import pointer, so winmm is not needed for it.
static LONG WINAPI fake_mmioSeek(HMMIO, LONG off, int) { return fails() ? -1 : off; }
extern "C" void *__imp_mmioSeek = (void *)fake_mmioSeek;

// ---- sndstream and the EAX unit (the module's world) --------------------------------------------------------------------
CRITICAL_SECTION snd_stream_lock;
snd_stream_slot snd_streams[SND_MAX_STREAMS];
static int next_handle = 0x100;
static DWORD rnd_size()
{
    switch (pick(6)) {
    case 0: return 0;
    case 1: return (DWORD)pick(16);
    case 2: return (1u << 24) + (DWORD)pick(1000);   // past f32's exact integers
    default: return (DWORD)pick(70000);
    }
}
int wav_open(const char *, int, HMMIO *out, WAVEFORMATEX **fmt, WAVEFORMATEX **pcm, MMCKINFO *riff)
{
    if (fails()) {
        if (chance(50)) *out = (HMMIO)(intptr_t)next_handle++;
        return -1;
    }
    *out = (HMMIO)(intptr_t)next_handle++;
    WAVEFORMATEX *f = (WAVEFORMATEX *)calloc(1, sizeof(WAVEFORMATEX) + 32);
    int k = pick(10);
    f->wFormatTag = k < 6 ? WAVE_FORMAT_ADPCM : k < 9 ? WAVE_FORMAT_PCM : 3;
    f->nChannels = (WORD)(1 + pick(2));
    f->nSamplesPerSec = chance(50) ? 22050 : 11025 + pick(40000);
    f->wBitsPerSample = 4;
    WAVEFORMATEX *p = (WAVEFORMATEX *)calloc(1, sizeof(WAVEFORMATEX));
    p->wFormatTag = WAVE_FORMAT_PCM;
    p->nChannels = f->nChannels;
    p->nSamplesPerSec = f->nSamplesPerSec;
    p->wBitsPerSample = (WORD)(chance(80) ? 16 : 8 + pick(30));
    p->nBlockAlign = (WORD)(p->nChannels * p->wBitsPerSample / 8);
    p->nAvgBytesPerSec = p->nSamplesPerSec * p->nBlockAlign;
    *fmt = f;
    *pcm = p;
    riff->ckid = 0x46464952;
    riff->cksize = rnd_size();
    riff->dwDataOffset = 12;
    return 0;
}
int wav_descend_data(HMMIO *, MMCKINFO *data, MMCKINFO *)
{
    if (fails())
        return -1;
    data->ckid = 0x61746164;
    data->cksize = (DWORD)pick(5000) * (chance(20) ? 13 : 1);
    data->dwDataOffset = 44;
    return 0;
}
int wav_read(HMMIO, UINT bytes, BYTE *dest, MMCKINFO *ck, UINT *read)
{
    if (bytes > ck->cksize)
        bytes = ck->cksize;
    ck->cksize -= bytes;
    UINT i;
    for (i = 0; i < bytes; i++)
        dest[i] = (BYTE)rnd();
    if (fails()) {
        *read = 0;
        return -1;
    }
    *read = i;
    return 0;
}
void wav_close(HMMIO *h) { *h = NULL; }
int acm_stream_open(WAVEFORMATEX *src, WAVEFORMATEX *dst, HACMSTREAM *out, int bits)
{
    dst->wBitsPerSample = (WORD)bits;
    dst->nChannels = src->nChannels;
    dst->nBlockAlign = (WORD)(dst->nChannels * bits / 8);
    dst->nAvgBytesPerSec = dst->nBlockAlign * src->nSamplesPerSec;
    dst->wFormatTag = WAVE_FORMAT_PCM;
    dst->nSamplesPerSec = src->nSamplesPerSec;
    dst->cbSize = 0;
    if (fails())
        return -1;
    *out = (HACMSTREAM)(intptr_t)next_handle++;
    return 0;
}
int acm_stream_close(HACMSTREAM) { return fails() ? -1 : 0; }
int acm_stream_size(HACMSTREAM, DWORD n) { return fails() ? -1 : (int)(n / 4 + (DWORD)pick(3)); }
int acm_stream_size_b(HACMSTREAM, DWORD n) { return fails() ? -1 : (int)(n * 4 > (1u << 22) ? 1u << 22 : n * 4); }
int acm_convert(HACMSTREAM, void *, DWORD src_len, void *dst, DWORD dst_len, DWORD *dst_used, DWORD *src_used)
{
    if (fails()) {
        *dst_used = 0;   // (written, so the C++ reads no stack garbage: the driver is a function of its seed)
        *src_used = src_len;
        return chance(50) ? -1 : 1;
    }
    DWORD n = src_len * 4 < dst_len ? src_len * 4 : dst_len;
    for (DWORD i = 0; i < n; i++)
        ((BYTE *)dst)[i] = (BYTE)rnd();
    *dst_used = n;
    *src_used = chance(30) && src_len ? src_len - 1 - (DWORD)pick((int)src_len) % (src_len) : src_len;
    if (*src_used > src_len)
        *src_used = src_len;
    return 0;
}
void acm_close() {}
void snd_stream_init()
{
    InitializeCriticalSection(&snd_stream_lock);
    for (int i = 0; i < SND_MAX_STREAMS; i++) {
        snd_streams[i].timer = 0;
        snd_streams[i].channel = -1;
        snd_streams[i].buffer = -1;
    }
}
void snd_stream_close_all()
{
    for (int i = 0; i < SND_MAX_STREAMS; i++)
        snd_streams[i].flags = 0;
    DeleteCriticalSection(&snd_stream_lock);
}
void snd_stream_stop(int stream)
{
    snd_streams[stream].flags = 0;
    snd_streams[stream].buffer = -1;
    snd_streams[stream].channel = -1;
}
int snd_stream_start(int buffer, int channel, bool looping)
{
    if (fails())
        return -1;
    for (int i = 0; i < SND_MAX_STREAMS; i++)
        if (!(snd_streams[i].flags & SND_STREAM_USED)) {
            snd_streams[i].flags = SND_STREAM_USED | (looping ? SND_STREAM_LOOPING : 0);
            snd_streams[i].buffer = buffer;
            snd_streams[i].channel = channel;
            return i;
        }
    return -1;
}
int eax_init()
{
    if (chance(30))
        ds_disable_eax();   // the real eax_init's failure path calls back into the module
    (void)ds_get_eax_property_set();
    return fails() ? -1 : 0;
}
void eax_close() {}
void eax_buffer_init(IUnknown *) {}
int eax_set_environment_by_name(const char *) { return fails() ? -1 : 0; }

// A crash prints where (the exe's offsets, for llvm-symbolizer) and the case.
static int cur_case = -1, cur_op = -1;
static LONG WINAPI on_crash(EXCEPTION_POINTERS *e)
{
    if (e->ExceptionRecord->ExceptionCode != EXCEPTION_ACCESS_VIOLATION)
        return EXCEPTION_CONTINUE_SEARCH;
    void *frames[24];
    USHORT n = RtlCaptureStackBackTrace(0, 24, frames, NULL);
    char *base = (char *)GetModuleHandleA(NULL);
    printf("CRASH case %d op %d at +0x%llx:", cur_case, cur_op, (unsigned long long)((char *)e->ExceptionRecord->ExceptionAddress - base));
    for (USHORT i = 0; i < n; i++)
        printf(" +0x%llx", (unsigned long long)((char *)frames[i] - base));
    printf("\n");
    fflush(stdout);
    return EXCEPTION_CONTINUE_SEARCH;
}

// ---- The driver ----------------------------------------------------------------------------------------------------------
static const char *const names[] = { "foot_step", "FOOT_STEP", "music\\theme", "\xe9t\xe9", "a", "", "spell_fire",
    "spell_ice", "door", "Door", "voice_\x80\x81", "x" };
static int sigs[64], nsigs;
static int loaded[64], nloaded;
static int any_sig() { return nsigs && chance(85) ? sigs[pick(nsigs)] : pick(3) - 1 + (chance(50) ? 0 : pick(100000)); }
static int any_buffer() { return nloaded && chance(85) ? loaded[pick(nloaded)] : pick(300) - 20; }
static int live_buffer() { return nloaded ? loaded[pick(nloaded)] : -1; }
static void add_sig(int s) { if (s >= 0) sigs[nsigs < 64 ? nsigs++ : pick(64)] = s; }
static vector3 rnd_vec() { vector3 v; v.x = rnd_float(); v.y = rnd_float(); v.z = rnd_float(); return v; }

// A paused channel whose buffer is gone: the original's ds_unpause_all calls through NULL there (a fading, paused
// channel is handed out by ds_find_free_channel without being released, and a failed DuplicateSoundBuffer then clears
// its buffer but not its flags; notes, "Found on the way"). The driver does not unpause then.
static bool paused_without_buffer()
{
    for (int i = 0; i < DS_MAX_CHANNELS; i++)
        if ((ds_channels[i].flags & DS_CHANNEL_PAUSED) && !ds_channels[i].pdsb)
            return true;
    return false;
}

// The same state leaves a signature on a channel with no buffer: ds_get_frequency and ds_set_frequency call through it.
static bool sig_has_buffer(int s)
{
    int ch = ds_get_channel(s);
    return ch >= 0 && ds_channels[ch].pdsb;
}

static void do_init()
{
    force_fail_csb = chance(30) ? 1 + pick(2) : 0;
    ds_init((HWND)0x1234, 22050, 16, 2, chance(50), chance(30), chance(60));
    force_fail_csb = 0;
    nsigs = 0;
}

int main(int argc, char **argv)
{
    setvbuf(stdout, NULL, _IONBF, 0);
    AddVectoredExceptionHandler(1, on_crash);
    int cases = argc > 1 ? atoi(argv[1]) : 2000;
    rng ^= (unsigned long long)(argc > 2 ? atoi(argv[2]) : 1) * 0x9e3779b97f4a7c15ull;
    fail_pct = 2 + pick(10);
    rust_ds_layer_frame();   // the report at exit
    printf("ds_layer difftest: %d cases, failure rate %d%%\n", cases, fail_pct);
    int fl = 0;
    bool trace = argc > 3;   // (debugging: each case on stderr)
    for (int n = 0; n < cases; n++) {
        if (!ds_initialized) {
            do_init();
            if (!ds_initialized)
                continue;
        }
        fake_now += pick(100);
        int op = pick(62);
        int b = any_buffer();
        cur_case = n, cur_op = op;
        if (trace)
            fprintf(stderr, "case %d op %d\n", n, op);
        switch (op) {
        case 0: case 1: case 2: case 3: {
            int i = ds_load_buffer(names[pick(12)], "sounds\\x.wav", pick(1000), pick(6) - 1, chance(20));
            if (i >= 0 && nloaded < 64) loaded[nloaded++] = i;
            break;
        }
        case 4: if (nloaded) { int k = pick(nloaded); ds_unload_buffer(loaded[k]); loaded[k] = loaded[--nloaded]; } break;
        case 5: case 6: case 7: case 8: {
            int c = live_buffer();
            if (c >= 0 && ds_buffers[c].pdsb) add_sig(ds_play(c, rnd_float(), rnd_float(), chance(30) ? 1 : chance(50) ? 0x100 : 0, pick(5)));
            break;
        }
        case 9: {
            int c = live_buffer();
            if (c >= 0 && ds_buffers[c].pdsb && ds3d_listener) {   // (the C++ commits through the listener unchecked)
                vector3 p = rnd_vec(), v = rnd_vec();
                add_sig(ds_play_3d(c, &p, &v, rnd_float(), rnd_float(), rnd_float(), chance(40), pick(5)));
            }
            break;
        }
        case 10: {
            int c = live_buffer();
            if (c >= 0 && ds_buffers[c].pcm_format && ds_buffers[c].format) add_sig(ds_play_streamed(c, rnd_float(), rnd_float(), chance(50), 1.0f));
            break;
        }
        case 11: case 12: ds_stop(any_sig()); break;
        case 13: case 14: { static const int edge[] = { 0, 74, 75, 76, 149, 150, 225, 300, 750 };   // (the 75 ms steps)
                            ds_stop_fade(any_sig(), pick(3) ? pick(3000) : edge[pick(9)]); break; }
        case 15: case 16: case 17: fake_now += 75; ds_do_frame(); break;
        case 18: ds_set_volume(any_sig(), rnd_float()); break;
        case 19: ds_set_pan(any_sig(), rnd_float()); break;
        case 20: { int s = any_sig(); if (sig_has_buffer(s)) ds_set_frequency(s, (unsigned)pick(100000)); break; }   // (not with a dead signature: ds_channels[-1])
        case 21: ds_is_playing(any_sig()); break;
        case 22: { int c = live_buffer(); if (c >= 0 && ds_buffers[c].pcm_format) { int r = 0, bb = 0, ch = 0; ds_get_format(c, &r, chance(50) ? &bb : NULL, &ch); } break; }
        case 23: { unsigned f = 0; int s = any_sig(); if (ds_get_channel(s) < 0 || sig_has_buffer(s)) ds_get_frequency(s, &f); break; }
        case 24: ds_get_num_playing_channels(); break;
        case 25: ds_set_group_volume(pick(7) - 2, rnd_float()); break;
        case 26: if (b < 0 || b >= DS_MAX_BUFFERS || ds_buffers[b].pcm_format) ds_estimate_duration(b); break;
        case 27: ds_pause_all(chance(50) ? 1 : chance(50) ? 0x200 : 0); break;
        case 28: if (!paused_without_buffer()) ds_unpause_all(); break;
        case 29: if (chance(20)) ds_stop_all(); break;
        case 30: ds_find_free_buffer(chance(5) ? NULL : names[pick(12)]); break;
        case 31: ds_find_buffer(names[pick(12)]); break;
        case 32: ds_volume_to_attenuation(rnd_float()); break;
        case 33: { static const unsigned codes[] = { 0, 0x8878000a, 0x88780082, 0x88780064, 0x88780096, 0x8878001e, 0x80004005,
                       0x88780032, 0x80070057, 0x80040110, 0x88780078, 0x8007000e, 0x887800a0, 0x88780046, 0x887800aa, 0x80004001, 7 };
                   ds_error_string((HRESULT)codes[pick(17)]); break; }
        case 34: ds_is_ds3d_enabled(); ds_is_eax_enabled(); ds_get_primary_buffer(); ds_get_eax_property_set(); break;
        case 35: if (chance(10)) ds_disable_eax(); break;
        case 36: ds_set_eax_environment(names[pick(12)]); break;
        case 37: { vector3 p = rnd_vec(), v = rnd_vec(); matrix m; float *f = (float *)&m; for (int i = 0; i < 9; i++) f[i] = rnd_float();
                   ds3d_update_listener(&p, &v, &m); break; }
        case 38: { int s = any_sig(), ch = ds_get_channel(s); if (ch >= 0 && ds_channels[ch].pds3db && ds3d_listener) { vector3 p = rnd_vec(), v = rnd_vec();
                   ds3d_update_buffer(chance(10) ? -1 : ch, rnd_float(), rnd_float(), &p, &v); } break; }
        case 39: if (chance(5)) { ds3d_close(); } break;
        case 40: if (chance(5)) ds3d_init(chance(50)); break;
        case 41: if (ds_primary_buffer && chance(20)) ds3d_init_listener(); break;
        case 42: if (chance(3)) ds3d_release_listener(); break;
        case 43: if (chance(3) && ds_direct_sound) ds_eax_init(); break;
        case 44: if (chance(8)) { ds_close(); nloaded = 0; } break;
        case 45: { int c = live_buffer(); if (c >= 0 && ds_buffers[c].pdsb) ds_is_3d_buffer(ds_buffers[c].pdsb); break; }
        case 46: { int c = live_buffer(); int ch = pick(DS_MAX_CHANNELS);
                   if (c >= 0 && ds_buffers[c].pdsb && !ds_channels[ch].pdsb) ds_duplicate_buffer(ds_buffers[c].pdsb, ch); break; }
        case 47: { int c = live_buffer(); if (c >= 0 && ds_buffers[c].pdsb) { IDirectSound3DBuffer *o = (IDirectSound3DBuffer *)(intptr_t)0x1230; ds_get_3d_interface(ds_buffers[c].pdsb, &o); } break; }
        case 48: ds_channel_is_playing(pick(DS_MAX_CHANNELS)); break;
        case 49: { int ch = pick(DS_MAX_CHANNELS); if (ds_channels[ch].pdsb) ds_channel_unpause(ch); break; }
        case 50: { int ch = pick(DS_MAX_CHANNELS); if (chance(30)) ds_channel_release(ch); else ds_channel_update_fade(ch); break; }
        case 51: ds_find_free_channel(pick(9)); break;
        case 52: if (chance(5)) ds_close_channels(); break;
        case 53: { // a buffer record re-read: the loaders on their own (a free record, a name set by hand)
            int i = ds_find_buffer(names[pick(12)]);
            if (i >= 0 && ds_buffers[i].hash == -1) {
                strcpy(ds_buffers[i].path, "sounds\\y.wav");
                int which = pick(5);
                if (which == 0) ds_wav_open(i);
                else if (which == 1) { if (!ds_wav_open(i)) { if (ds_buffers[i].format->wFormatTag == WAVE_FORMAT_ADPCM) ds_load_buffer_acm(i); else ds_create_buffer(i); } }
                else ds_load_buffer_data(i, chance(30));
                ds_sound_release(i);
            }
            break;
        }
        case 54: { int c = live_buffer(); int ch = pick(DS_MAX_CHANNELS);
                   if (c >= 0 && ds_buffers[c].pcm_format && ds_buffers[c].format && !ds_channels[ch].pdsb) { if (!ds_stream_open(c, ch)) ds_channel_release(ch); } break; }
        case 55: { int c = live_buffer(); if (c >= 0 && ds_buffers[c].pdsb) { MMCKINFO ck = ds_buffers[c].data_ck;
                   if (chance(50)) ds_fill_buffer((HMMIO)0x77, &ck, ds_buffers[c].pdsb, (unsigned)pick(9000));
                   else ds_stream_read_chunk((HMMIO)0x77, &ck, (HACMSTREAM)0x55, ds_buffers[c].pdsb, (unsigned)pick(9000)); } break; }
        case 56: if (chance(2)) { ds_close_buffers(); nloaded = 0; } break;
        case 57: if (chance(2)) { ds_init_channels(); nsigs = 0; } break;   // (leaks the duplicates: a test only)
        case 59: if (chance(10)) ds_init_volume_table(); else if (chance(5)) { ds_init_buffers(); nloaded = 0; } break;
        case 58: { int ch = pick(DS_MAX_CHANNELS); if (!ds_channels[ch].pdsb) ds_channel_init(ch); break; }
        case 60: {   // a fade that ends on 0.0 exactly: volume k/4 over 75 or 150 ms, two fade steps
            int c = live_buffer();
            if (c >= 0 && ds_buffers[c].pdsb) {
                int s = ds_play(c, (float)(1 + pick(4)) / 4.0f, 0.0f, 0, 0);
                add_sig(s);
                ds_stop_fade(s, chance(50) ? 75 : 150);
                for (int k = 0; k < 3; k++) { fake_now += 80; ds_do_frame(); }
            }
            break;
        }
        case 61:   // ds_init again with EAX asked and the primary buffer failing once (the C2 retry without 3D)
            if (chance(30)) {
                ds_close();
                nloaded = 0;
                force_fail_csb = 1;
                ds_init((HWND)0x1234, 22050, 16, 2, chance(50), true, true);
                force_fail_csb = 0;
                nsigs = 0;
            }
            break;
        default: ds_get_channel(any_sig()); break;
        }
        fl++;
    }
    if (chance(50))
        ds_close();
    printf("ds_layer difftest: %d calls driven\n", fl);
    return 0;
}
