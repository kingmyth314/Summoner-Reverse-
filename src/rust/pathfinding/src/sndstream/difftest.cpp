// sndstream/difftest.cpp - the differential test of the Rust port's module sndstream (round 9, 2026-12-17;
// src/rust/notes/sndstream.md; run by tools/rust-sndstream-difftest.mjs). Not original source.
//
// The unit vsdk/unnamed_sndstream_0x566560.cpp (compiled with RUST_SNDSTREAM: its bodies are cpp_*) and the Rust
// (sndstream.rs, compiled alone) run the same random cases, one side after the other, on the same world:
//   - mmio and ACM are the real ones (msacm32's MS-ADPCM driver, winmm's mmio) over wave files this test writes
//     (PCM 8/16-bit, MS-ADPCM mono/stereo made with ACM itself, a file inside a bigger one, and broken files);
//   - the DirectSound buffer is a fake (a ring in memory with a scripted play cursor), the multimedia timer a fake
//     (ids in order; it never calls back: the test calls the timer callback itself);
//   - any world call can be made to fail (one per case, at a random index), so every error exit runs.
// Each side's world calls are logged in a side-free form (handles and blocks by creation order, buffers by hash), with
// the results and the state after each step (snd_streams, the buffers' records, the ACM driver state, the ring). The
// two logs must be equal. Exit code 0 only if every case agrees.
#include <windows.h>
#include <mmsystem.h>
#include <mmreg.h>
#include <msacm.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <string>
#include <vector>
#include "vsdk/snd/unnamed_sndstream_0x566560.h"
#include "engine/rust/sndstream_rust.h"
#if __has_include("modern/ds_shims.h")
#include "modern/ds_shims.h"
#endif
#ifdef SNDSTREAM_DIFFTEST_CHECK
// the glue's snapshot reads the rand state (rust_glue.h): the stand-in accessor (README, "Shared helpers")
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"
#endif

// ---- the data the unit and the Rust read (the ds layer's, here) ------------------------------------------------------------
RealtimeTimer::RealtimeTimer() {}
ds_buffer ds_buffers[DS_MAX_BUFFERS];
ds_channel ds_channels[DS_MAX_CHANNELS];
ubyte ds_stream_src_buffer[DS_STREAM_SRC_SIZE];

// ---- the log ---------------------------------------------------------------------------------------------------------------
static std::string g_log;
static void L(const char *fmt, ...)
{
    char b[512];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(b, sizeof b, fmt, ap);
    va_end(ap);
    g_log += b;
    g_log += '\n';
}
static unsigned long long fnv(const void *p, size_t n)
{
    const unsigned char *b = (const unsigned char *)p;
    unsigned long long h = 1469598103934665603ull;
    for (size_t i = 0; i < n && b; i++)
        h = (h ^ b[i]) * 1099511628211ull;
    return h;
}
// Handles and blocks by creation order (the two sides get other pointers from the OS).
struct idmap {
    std::vector<std::pair<const void *, int>> v;
    int next;
    void reset() { v.clear(); next = 1; }
    int add(const void *p) { v.push_back(std::make_pair(p, next)); return next++; }
    int get(const void *p) const
    {
        if (!p)
            return 0;
        for (size_t i = v.size(); i-- > 0;)
            if (v[i].first == p)
                return v[i].second;
        return -1;
    }
};
static idmap g_mmio, g_acms, g_drv, g_mem;

// ---- the fault injection ------------------------------------------------------------------------------------------------------
static int g_calls, g_fail_at;
static bool fail_now() { return g_calls++ == g_fail_at; }

// ---- the fake DirectSound buffer -------------------------------------------------------------------------------------------------
struct FakeDSB : IDirectSoundBuffer {
    std::vector<unsigned char> ring;   // ring_size bytes + room past the end (fill_acm may copy more than n2)
    DWORD size, play;
    HRESULT __stdcall QueryInterface(REFIID, void **) { L("dsb QueryInterface"); return E_NOINTERFACE; }
    ULONG __stdcall AddRef() { return 1; }
    ULONG __stdcall Release() { return 1; }
    HRESULT __stdcall GetCaps(DSBCAPS *) { L("dsb GetCaps"); return E_NOTIMPL; }
    HRESULT __stdcall GetCurrentPosition(DWORD *p, DWORD *w)
    {
        if (fail_now()) {
            L("dsb GetCurrentPosition = fail");
            return E_FAIL;
        }
        *p = play;
        *w = play;
        L("dsb GetCurrentPosition = %lu", (unsigned long)play);
        return DS_OK;
    }
    HRESULT __stdcall GetFormat(WAVEFORMATEX *, DWORD, DWORD *) { L("dsb GetFormat"); return E_NOTIMPL; }
    HRESULT __stdcall GetVolume(LONG *) { L("dsb GetVolume"); return E_NOTIMPL; }
    HRESULT __stdcall GetPan(LONG *) { L("dsb GetPan"); return E_NOTIMPL; }
    HRESULT __stdcall GetFrequency(DWORD *) { L("dsb GetFrequency"); return E_NOTIMPL; }
    HRESULT __stdcall GetStatus(DWORD *) { L("dsb GetStatus"); return E_NOTIMPL; }
    HRESULT __stdcall Initialize(void *, const DSBUFFERDESC *) { L("dsb Initialize"); return E_NOTIMPL; }
    HRESULT __stdcall Lock(DWORD off, DWORD bytes, void **p1, DWORD *n1, void **p2, DWORD *n2, DWORD flags)
    {
        if (fail_now() || off >= size) {
            L("dsb Lock %lu %lu %lu = fail", (unsigned long)off, (unsigned long)bytes, (unsigned long)flags);
            return E_FAIL;
        }
        if (bytes > size)
            bytes = size;
        DWORD a = bytes < size - off ? bytes : size - off;
        *p1 = &ring[off];
        *n1 = a;
        if (bytes > a) {
            *p2 = &ring[0];
            *n2 = bytes - a;
        } else {
            *p2 = NULL;
            *n2 = 0;
        }
        L("dsb Lock %lu %lu %lu = %lu %lu", (unsigned long)off, (unsigned long)bytes, (unsigned long)flags, (unsigned long)*n1,
          (unsigned long)*n2);
        return DS_OK;
    }
    HRESULT __stdcall Play(DWORD, DWORD, DWORD) { L("dsb Play"); return E_NOTIMPL; }
    HRESULT __stdcall SetCurrentPosition(DWORD) { L("dsb SetCurrentPosition"); return E_NOTIMPL; }
    HRESULT __stdcall SetFormat(const WAVEFORMATEX *) { L("dsb SetFormat"); return E_NOTIMPL; }
    HRESULT __stdcall SetVolume(LONG) { L("dsb SetVolume"); return E_NOTIMPL; }
    HRESULT __stdcall SetPan(LONG) { L("dsb SetPan"); return E_NOTIMPL; }
    HRESULT __stdcall SetFrequency(DWORD) { L("dsb SetFrequency"); return E_NOTIMPL; }
    HRESULT __stdcall Stop() { L("dsb Stop"); return DS_OK; }
    HRESULT __stdcall Unlock(void *p1, DWORD n1, void *p2, DWORD n2)
    {
        long o1 = p1 ? (long)((unsigned char *)p1 - &ring[0]) : -1;
        long o2 = p2 ? (long)((unsigned char *)p2 - &ring[0]) : -1;
        L("dsb Unlock @%ld %lu #%llx @%ld %lu #%llx", o1, (unsigned long)n1, fnv(p1, n1), o2, (unsigned long)n2, fnv(p2, n2));
        return DS_OK;
    }
    HRESULT __stdcall Restore() { L("dsb Restore"); return E_NOTIMPL; }
};
static FakeDSB g_dsb;

// ---- the world: timer, mmio, ACM (the unit calls these as ds_shim_*, the Rust through sndstream_w_*) -------------------------
static int g_side;   // 0 the C++, 1 the Rust
static unsigned g_timer_next;
#ifndef SNDSTREAM_DIFFTEST_CHECK
extern "C" {
MMRESULT ds_shim_timeSetEvent(UINT delay, UINT res, LPTIMECALLBACK fn, DWORD_PTR user, UINT flags)
{
    unsigned id = fail_now() ? 0 : g_timer_next++;
    L("timeSetEvent %u %u %s %lld %u = %u", delay, res, fn == (LPTIMECALLBACK)snd_timer_proc ? "public" : "OTHER",
      (long long)user, flags, id);
    return id;
}
MMRESULT ds_shim_timeKillEvent(UINT id) { L("timeKillEvent %u", id); return 0; }
MMRESULT ds_shim_timeBeginPeriod(UINT p) { L("timeBeginPeriod %u", p); return 0; }
MMRESULT ds_shim_timeEndPeriod(UINT p) { L("timeEndPeriod %u", p); return 0; }

HMMIO ds_shim_mmioOpenA(LPSTR path, LPMMIOINFO info, DWORD flags)
{
    HMMIO h = fail_now() ? NULL : mmioOpenA(path, info, flags);
    int id = h ? g_mmio.add(h) : 0;
    L("mmioOpen #%llx %d %lx = m%d", fnv(path, strlen(path)), info != NULL, (unsigned long)flags, id);
    return h;
}
MMRESULT ds_shim_mmioClose(HMMIO h, UINT flags)
{
    MMRESULT r = mmioClose(h, flags);
    L("mmioClose m%d %u = %u", g_mmio.get(h), flags, r);
    return r;
}
LONG ds_shim_mmioSeek(HMMIO h, LONG off, int origin)
{
    LONG r = fail_now() ? -1 : mmioSeek(h, off, origin);
    L("mmioSeek m%d %ld %d = %ld", g_mmio.get(h), off, origin, r);
    return r;
}
LONG ds_shim_mmioRead(HMMIO h, HPSTR buf, LONG n)
{
    LONG r = fail_now() ? -1 : mmioRead(h, buf, n);
    L("mmioRead m%d %ld = %ld #%llx", g_mmio.get(h), n, r, r > 0 ? fnv(buf, r) : 0ull);
    return r;
}
MMRESULT ds_shim_mmioDescend(HMMIO h, LPMMCKINFO ck, const MMCKINFO *parent, UINT flags)
{
    DWORD in = ck->ckid;
    MMRESULT r = fail_now() ? MMIOERR_CHUNKNOTFOUND : mmioDescend(h, ck, parent, flags);
    L("mmioDescend m%d %08lx parent %s %u = %u: %08lx %lu %08lx %lu", g_mmio.get(h), (unsigned long)in,
      parent ? "yes" : "no", flags, r, (unsigned long)ck->ckid, r ? 0ul : (unsigned long)ck->cksize,
      r == 0 && (ck->ckid == FOURCC_RIFF || ck->ckid == FOURCC_LIST) ? (unsigned long)ck->fccType : 0ul,
      r ? 0ul : (unsigned long)ck->dwDataOffset);   // a failed descend writes nothing; wav_open's ck is uninitialised
    return r;
}
MMRESULT ds_shim_mmioAscend(HMMIO h, LPMMCKINFO ck, UINT flags)
{
    MMRESULT r = fail_now() ? MMIOERR_CANNOTSEEK : mmioAscend(h, ck, flags);
    L("mmioAscend m%d %08lx %lu %lu %u = %u", g_mmio.get(h), (unsigned long)ck->ckid, (unsigned long)ck->cksize,
      (unsigned long)ck->dwDataOffset, flags, r);
    return r;
}
static void log_info(const char *what, HMMIO h, const MMIOINFO *i, MMRESULT r)
{
    L("%s m%d = %u: %ld %ld", what, g_mmio.get(h), r, r ? 0l : (long)(i->pchNext - i->pchBuffer),
      r ? 0l : (long)(i->pchEndRead - i->pchNext));
}
MMRESULT ds_shim_mmioGetInfo(HMMIO h, LPMMIOINFO info, UINT flags)
{
    MMRESULT r = fail_now() ? MMIOERR_UNBUFFERED : mmioGetInfo(h, info, flags);
    log_info("mmioGetInfo", h, info, r);
    return r;
}
MMRESULT ds_shim_mmioAdvance(HMMIO h, LPMMIOINFO info, UINT flags)
{
    L("mmioAdvance in %ld", (long)(info->pchNext - info->pchBuffer));
    MMRESULT r = fail_now() ? MMIOERR_CANNOTREAD : mmioAdvance(h, info, flags);
    log_info("mmioAdvance", h, info, r);
    return r;
}
MMRESULT ds_shim_mmioSetInfo(HMMIO h, LPCMMIOINFO info, UINT flags)
{
    long at = (long)(info->pchNext - info->pchBuffer);
    MMRESULT r = fail_now() ? MMIOERR_UNBUFFERED : mmioSetInfo(h, info, flags);
    L("mmioSetInfo m%d %ld = %u", g_mmio.get(h), at, r);
    return r;
}

static DWORD g_version_override;
DWORD ds_shim_acmGetVersion(void)
{
    DWORD v = fail_now() ? 0x03000000 : acmGetVersion();
    L("acmGetVersion = %s", v < 0x3320000 ? "old" : "ok");
    return v;
}
MMRESULT ds_shim_acmDriverEnum(ACMDRIVERENUMCB fn, DWORD_PTR inst, DWORD flags)
{
    L("acmDriverEnum %s %lld %lx", fn == (ACMDRIVERENUMCB)acm_driver_enum_callback ? "public" : "OTHER", (long long)inst,
      (unsigned long)flags);
    MMRESULT r = fail_now() ? MMSYSERR_ERROR : acmDriverEnum(fn, inst, flags);
    L("acmDriverEnum = %u", r);
    return r;
}
MMRESULT ds_shim_acmDriverDetailsA(HACMDRIVERID id, LPACMDRIVERDETAILSA dd, DWORD flags)
{
    MMRESULT r = fail_now() ? MMSYSERR_ERROR : acmDriverDetailsA(id, dd, flags);
    L("acmDriverDetails %p %lu %lu = %u %.32s", (void *)id, (unsigned long)dd->cbStruct, (unsigned long)flags, r,
      r ? "" : dd->szShortName);
    return r;
}
MMRESULT ds_shim_acmMetrics(HACMOBJ obj, UINT metric, LPVOID out)
{
    MMRESULT r = fail_now() ? MMSYSERR_ERROR : acmMetrics(obj, metric, out);
    L("acmMetrics %p %u = %u", (void *)obj, metric, r);
    return r;
}
MMRESULT ds_shim_acmDriverOpen(LPHACMDRIVER out, HACMDRIVERID id, DWORD flags)
{
    MMRESULT r = fail_now() ? MMSYSERR_ERROR : acmDriverOpen(out, id, flags);
    L("acmDriverOpen %p %lu = %u r%d", (void *)id, (unsigned long)flags, r, r ? 0 : g_drv.add(*out));
    return r;
}
MMRESULT ds_shim_acmDriverPriority(HACMDRIVERID id, DWORD prio, DWORD flags)
{
    MMRESULT r = fail_now() ? MMSYSERR_ERROR : acmDriverPriority(id, prio, flags);
    L("acmDriverPriority %p %lu %lu = %u", (void *)id, (unsigned long)prio, (unsigned long)flags, r);
    return r;
}
MMRESULT ds_shim_acmDriverClose(HACMDRIVER h, DWORD flags)
{
    MMRESULT r = acmDriverClose(h, flags);
    L("acmDriverClose r%d %lu = %u", g_drv.get(h), (unsigned long)flags, r);
    return r;
}
MMRESULT ds_shim_acmStreamOpen(LPHACMSTREAM out, HACMDRIVER drv, LPWAVEFORMATEX src, LPWAVEFORMATEX dst, LPWAVEFILTER filter,
                               DWORD_PTR cb, DWORD_PTR inst, DWORD flags)
{
    MMRESULT r = fail_now() ? ACMERR_NOTPOSSIBLE : acmStreamOpen(out, drv, src, dst, filter, cb, inst, flags);
    L("acmStreamOpen r%d #%llx #%llx %d %lld %lld %lx = %u a%d", g_drv.get(drv), fnv(src, 18 + (src->wFormatTag != 1 ? src->cbSize : 0)),
      fnv(dst, 18), filter != NULL, (long long)cb, (long long)inst, (unsigned long)flags, r, r ? 0 : g_acms.add(*out));
    return r;
}
MMRESULT ds_shim_acmStreamClose(HACMSTREAM s, DWORD flags)
{
    MMRESULT r = acmStreamClose(s, flags);
    L("acmStreamClose a%d %lu = %u", g_acms.get(s), (unsigned long)flags, r);
    return r;
}
MMRESULT ds_shim_acmStreamSize(HACMSTREAM s, DWORD in, LPDWORD out, DWORD flags)
{
    MMRESULT r = fail_now() ? MMSYSERR_ERROR : acmStreamSize(s, in, out, flags);
    L("acmStreamSize a%d %lu %lu = %u %lu", g_acms.get(s), (unsigned long)in, (unsigned long)flags, r, r ? 0ul : (unsigned long)*out);
    return r;
}
static void log_hdr(const char *what, HACMSTREAM s, const ACMSTREAMHEADER *h, MMRESULT r)
{
    L("%s a%d %lu %lu %lu = %u %lu %lu #%llx", what, g_acms.get(s), (unsigned long)h->cbStruct, (unsigned long)h->cbSrcLength,
      (unsigned long)h->cbDstLength, r, r ? 0ul : (unsigned long)h->cbSrcLengthUsed, r ? 0ul : (unsigned long)h->cbDstLengthUsed,
      r ? 0ull : fnv(h->pbDst, h->cbDstLengthUsed));
}
MMRESULT ds_shim_acmStreamPrepareHeader(HACMSTREAM s, LPACMSTREAMHEADER h, DWORD flags)
{
    L("acmStreamPrepareHeader src #%llx", fnv(h->pbSrc, h->cbSrcLength));
    MMRESULT r = fail_now() ? MMSYSERR_ERROR : acmStreamPrepareHeader(s, h, flags);
    log_hdr("acmStreamPrepareHeader", s, h, r);
    return r;
}
MMRESULT ds_shim_acmStreamConvert(HACMSTREAM s, LPACMSTREAMHEADER h, DWORD flags)
{
    // The injected event here is not a failure but a converter that leaves the last 7 source bytes unused (MS-ADPCM
    // converted every read whole in every case): fill_acm and ds_stream_read_chunk then seek back over them.
    bool short_use = fail_now();
    MMRESULT r = acmStreamConvert(s, h, flags);
    if (r == 0 && short_use && h->cbSrcLengthUsed > 7)
        h->cbSrcLengthUsed -= 7;
    log_hdr("acmStreamConvert", s, h, r);
    return r;
}
MMRESULT ds_shim_acmStreamUnprepareHeader(HACMSTREAM s, LPACMSTREAMHEADER h, DWORD flags)
{
    MMRESULT r = fail_now() ? MMSYSERR_ERROR : acmStreamUnprepareHeader(s, h, flags);
    log_hdr("acmStreamUnprepareHeader", s, h, r);
    return r;
}

// ---- the Rust's world calls (the glue's names) ----
HRESULT sndstream_w_dsb_get_current_position(void *b, DWORD *play, DWORD *write)
{
    return ((IDirectSoundBuffer *)b)->GetCurrentPosition(play, write);
}
HRESULT sndstream_w_dsb_lock(void *b, DWORD off, DWORD bytes, void **p1, DWORD *n1, void **p2, DWORD *n2, DWORD flags)
{
    return ((IDirectSoundBuffer *)b)->Lock(off, bytes, p1, n1, p2, n2, flags);
}
HRESULT sndstream_w_dsb_unlock(void *b, void *p1, DWORD n1, void *p2, DWORD n2) { return ((IDirectSoundBuffer *)b)->Unlock(p1, n1, p2, n2); }
HRESULT sndstream_w_dsb_stop(void *b) { return ((IDirectSoundBuffer *)b)->Stop(); }
MMRESULT sndstream_w_timeSetEvent(UINT d, UINT r, LPTIMECALLBACK fn, DWORD_PTR u, UINT f) { return ds_shim_timeSetEvent(d, r, fn, u, f); }
MMRESULT sndstream_w_timeKillEvent(UINT id) { return ds_shim_timeKillEvent(id); }
MMRESULT sndstream_w_timeBeginPeriod(UINT p) { return ds_shim_timeBeginPeriod(p); }
MMRESULT sndstream_w_timeEndPeriod(UINT p) { return ds_shim_timeEndPeriod(p); }
HMMIO sndstream_w_mmioOpenA(LPSTR path, LPMMIOINFO info, DWORD flags) { return ds_shim_mmioOpenA(path, info, flags); }
MMRESULT sndstream_w_mmioClose(HMMIO h, UINT flags) { return ds_shim_mmioClose(h, flags); }
LONG sndstream_w_mmioSeek(HMMIO h, LONG off, int origin) { return ds_shim_mmioSeek(h, off, origin); }
LONG sndstream_w_mmioRead(HMMIO h, HPSTR buf, LONG n) { return ds_shim_mmioRead(h, buf, n); }
MMRESULT sndstream_w_mmioDescend(HMMIO h, LPMMCKINFO ck, const MMCKINFO *p, UINT f) { return ds_shim_mmioDescend(h, ck, p, f); }
MMRESULT sndstream_w_mmioAscend(HMMIO h, LPMMCKINFO ck, UINT f) { return ds_shim_mmioAscend(h, ck, f); }
MMRESULT sndstream_w_mmioGetInfo(HMMIO h, LPMMIOINFO i, UINT f) { return ds_shim_mmioGetInfo(h, i, f); }
MMRESULT sndstream_w_mmioAdvance(HMMIO h, LPMMIOINFO i, UINT f) { return ds_shim_mmioAdvance(h, i, f); }
MMRESULT sndstream_w_mmioSetInfo(HMMIO h, LPCMMIOINFO i, UINT f) { return ds_shim_mmioSetInfo(h, i, f); }
MMRESULT sndstream_w_acmDriverDetailsA(HACMDRIVERID id, LPACMDRIVERDETAILSA dd, DWORD f) { return ds_shim_acmDriverDetailsA(id, dd, f); }
MMRESULT sndstream_w_acmMetrics(HACMOBJ o, UINT m, LPVOID out) { return ds_shim_acmMetrics(o, m, out); }
MMRESULT sndstream_w_acmStreamOpen(LPHACMSTREAM out, HACMDRIVER had, LPWAVEFORMATEX src, LPWAVEFORMATEX dst, LPWAVEFILTER fl,
                                   DWORD_PTR cb, DWORD_PTR inst, DWORD f)
{
    return ds_shim_acmStreamOpen(out, had, src, dst, fl, cb, inst, f);
}
MMRESULT sndstream_w_acmStreamClose(HACMSTREAM s, DWORD f) { return ds_shim_acmStreamClose(s, f); }
MMRESULT sndstream_w_acmStreamPrepareHeader(HACMSTREAM s, LPACMSTREAMHEADER h, DWORD f) { return ds_shim_acmStreamPrepareHeader(s, h, f); }
MMRESULT sndstream_w_acmStreamConvert(HACMSTREAM s, LPACMSTREAMHEADER h, DWORD f) { return ds_shim_acmStreamConvert(s, h, f); }
MMRESULT sndstream_w_acmStreamUnprepareHeader(HACMSTREAM s, LPACMSTREAMHEADER h, DWORD f) { return ds_shim_acmStreamUnprepareHeader(s, h, f); }
MMRESULT sndstream_w_acmStreamSize(HACMSTREAM s, DWORD n, LPDWORD out, DWORD f) { return ds_shim_acmStreamSize(s, n, out, f); }
DWORD sndstream_w_acmGetVersion() { return ds_shim_acmGetVersion(); }
MMRESULT sndstream_w_acmDriverEnum(ACMDRIVERENUMCB cb, DWORD_PTR inst, DWORD f) { return ds_shim_acmDriverEnum(cb, inst, f); }
MMRESULT sndstream_w_acmDriverOpen(LPHACMDRIVER out, HACMDRIVERID id, DWORD f) { return ds_shim_acmDriverOpen(out, id, f); }
MMRESULT sndstream_w_acmDriverPriority(HACMDRIVERID id, DWORD p, DWORD f) { return ds_shim_acmDriverPriority(id, p, f); }
MMRESULT sndstream_w_acmDriverClose(HACMDRIVER had, DWORD f) { return ds_shim_acmDriverClose(had, f); }

// ---- the side calls (the unit's check-build #defines and the Rust both come here) ----
void sndstream_w_EnterCriticalSection(CRITICAL_SECTION *cs) { L("Enter %s", cs == &snd_stream_lock ? "lock" : "OTHER"); EnterCriticalSection(cs); }
void sndstream_w_LeaveCriticalSection(CRITICAL_SECTION *cs) { L("Leave %s", cs == &snd_stream_lock ? "lock" : "OTHER"); LeaveCriticalSection(cs); }
void sndstream_w_InitializeCriticalSection(CRITICAL_SECTION *cs) { L("InitializeCS %s", cs == &snd_stream_lock ? "lock" : "OTHER"); InitializeCriticalSection(cs); }
void sndstream_w_DeleteCriticalSection(CRITICAL_SECTION *cs) { L("DeleteCS %s", cs == &snd_stream_lock ? "lock" : "OTHER"); DeleteCriticalSection(cs); }
HMODULE sndstream_w_LoadLibraryA(const char *name)
{
    HMODULE h = fail_now() ? NULL : LoadLibraryA(name);
    L("LoadLibrary %s = %s", name, h ? "ok" : "null");
    return h;
}
BOOL sndstream_w_FreeLibrary(HMODULE h) { L("FreeLibrary %s", h ? "ok" : "null"); return FreeLibrary(h); }
void *sndstream_w_malloc(size_t n)
{
    void *p = fail_now() ? NULL : malloc(n);
    L("malloc %zu = b%d", n, p ? g_mem.add(p) : 0);
    return p;
}
void sndstream_w_free(void *p) { L("free b%d", g_mem.get(p)); free(p); }

LPTIMECALLBACK const sndstream_cb_timer_proc = snd_timer_proc;
ACMDRIVERENUMCB const sndstream_cb_enum = acm_driver_enum_callback;
}
#else // SNDSTREAM_DIFFTEST_CHECK
// ---- check mode: the game's own pieces around the glue, as stubs ----
bool modern_host() { return false; }
int modern_ini_int(const char *, const char *, int d) { return d; }
void modern_ini_str(const char *, const char *, const char *d, char *out, int size) { snprintf(out, size, "%s", d); }
const char *modern_dir() { return "."; }
void modern_log(const char *, ...) {}
int exp_repro_frame, exp_repro_epochs;
static volatile LONG g_differs;
static std::string g_report;
static CRITICAL_SECTION g_report_lock;
void exp_log(const char *fmt, ...)
{
    char b[4096];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(b, sizeof b, fmt, ap);
    va_end(ap);
    if (strstr(b, " differs (")) {
        if (InterlockedIncrement(&g_differs) <= 10)
            printf("%s\n", b);
    } else if (strstr(b, "at exit") || strstr(b, "check mode")) {
        printf("%s\n", b);
    }
    fflush(stdout);
}
extern const GUID IID_IKsPropertySet = { 0x31efac30, 0x515c, 0x11d0, { 0xa9, 0xaa, 0x00, 0xaa, 0x00, 0x61, 0xbe, 0x93 } };
extern const GUID IID_IDirectSound3DBuffer = { 0x279afa86, 0x4981, 0x11ce, { 0xa5, 0x21, 0x00, 0x20, 0xaf, 0x0b, 0xe5, 0x60 } };
extern const GUID IID_IDirectSound3DListener = { 0x279afa84, 0x4981, 0x11ce, { 0xa5, 0x21, 0x00, 0x20, 0xaf, 0x0b, 0xe5, 0x60 } };
// The fake device the shims wrap (ds_shim_DirectSoundCreate calls DirectSoundCreate): its one buffer is the fake ring.
struct FakeDS : IDirectSound {
    HRESULT __stdcall QueryInterface(REFIID, void **) { return E_NOINTERFACE; }
    ULONG __stdcall AddRef() { return 1; }
    ULONG __stdcall Release() { return 1; }
    HRESULT __stdcall CreateSoundBuffer(const DSBUFFERDESC *, IDirectSoundBuffer **out, IUnknown *) { *out = &g_dsb; return DS_OK; }
    HRESULT __stdcall GetCaps(void *) { return E_NOTIMPL; }
    HRESULT __stdcall DuplicateSoundBuffer(IDirectSoundBuffer *, IDirectSoundBuffer **) { return E_NOTIMPL; }
    HRESULT __stdcall SetCooperativeLevel(HWND, DWORD) { return DS_OK; }
    HRESULT __stdcall Compact() { return DS_OK; }
    HRESULT __stdcall GetSpeakerConfig(DWORD *) { return E_NOTIMPL; }
    HRESULT __stdcall SetSpeakerConfig(DWORD) { return E_NOTIMPL; }
    HRESULT __stdcall Initialize(const GUID *) { return DS_OK; }
};
static FakeDS g_ds;
extern "C" HRESULT __stdcall DirectSoundCreate(const GUID *, IDirectSound **out, IUnknown *)
{
    *out = &g_ds;
    return DS_OK;
}
// EAX.DLL's creation call (imported by the shims; never called here)
static HRESULT __stdcall fake_eax_create(const GUID *, IDirectSound **out, IUnknown *)
{
    *out = NULL;
    return E_FAIL;
}
extern "C" HRESULT(__stdcall *__imp_EAXDirectSoundCreate)(const GUID *, IDirectSound **, IUnknown *) = fake_eax_create;
static IDirectSoundBuffer *g_dsb_proxy;   // the shims' proxy of the fake ring
void rust_sndstream_frame();
#endif // SNDSTREAM_DIFFTEST_CHECK

// ---- the two sides ------------------------------------------------------------------------------------------------------------
struct side_fns {
    MMRESULT (*start_timer)(int, int);
    void (*timer_proc)(UINT, UINT, snd_callback_param, snd_callback_param, snd_callback_param);
    void (*kill_timer)(snd_stream_slot *);
    unsigned (*get_writable)(int);
    int (*fill_acm)(int, unsigned, unsigned *);
    int (*fill_pcm)(int, unsigned, unsigned *);
    int (*fill_silence)(int, unsigned);
    void (*stop)(int);
    int (*rewind)(int);
    void (*service)(int);
    int (*find_free)();
    int (*start)(int, int, bool);
    void (*init)();
    void (*close_all)();
    BOOL (*enum_cb)(HACMDRIVERID, snd_callback_param, DWORD);
    int (*acm_open)(WAVEFORMATEX *, WAVEFORMATEX *, HACMSTREAM *, int);
    int (*acm_close_stream)(HACMSTREAM);
    int (*convert)(HACMSTREAM, void *, DWORD, void *, DWORD, DWORD *, DWORD *);
    int (*size)(HACMSTREAM, DWORD);
    int (*size_b)(HACMSTREAM, DWORD);
    int (*acm_init)();
    void (*acm_close)();
    int (*wav_open)(const char *, int, HMMIO *, WAVEFORMATEX **, WAVEFORMATEX **, MMCKINFO *);
    int (*descend)(HMMIO *, MMCKINFO *, MMCKINFO *);
    int (*wav_read)(HMMIO, UINT, BYTE *, MMCKINFO *, UINT *);
    void (*wav_close)(HMMIO *);
};
static void CALLBACK cpp_timer_proc_cb(UINT a, UINT b, snd_callback_param c, snd_callback_param d, snd_callback_param e)
{
    cpp_snd_timer_proc(a, b, c, d, e);
}
static const side_fns SIDES[2] = {
    { cpp_snd_start_timer, cpp_timer_proc_cb, cpp_snd_stream_kill_timer, cpp_snd_stream_get_writable, cpp_snd_stream_fill_acm,
      cpp_snd_stream_fill_pcm, cpp_snd_stream_fill_silence, cpp_snd_stream_stop, cpp_snd_stream_rewind, cpp_snd_stream_service,
      cpp_snd_stream_find_free, cpp_snd_stream_start, cpp_snd_stream_init, cpp_snd_stream_close_all, cpp_acm_driver_enum_callback,
      cpp_acm_stream_open, cpp_acm_stream_close, cpp_acm_convert, cpp_acm_stream_size, cpp_acm_stream_size_b, cpp_acm_init,
      cpp_acm_close, cpp_wav_open, cpp_wav_descend_data, cpp_wav_read, cpp_wav_close },
    { rs_sndstream_snd_start_timer, rs_sndstream_snd_timer_proc, rs_sndstream_snd_stream_kill_timer,
      rs_sndstream_snd_stream_get_writable, rs_sndstream_snd_stream_fill_acm, rs_sndstream_snd_stream_fill_pcm,
      rs_sndstream_snd_stream_fill_silence, rs_sndstream_snd_stream_stop, rs_sndstream_snd_stream_rewind,
      rs_sndstream_snd_stream_service, rs_sndstream_snd_stream_find_free, rs_sndstream_snd_stream_start, rs_sndstream_snd_stream_init,
      rs_sndstream_snd_stream_close_all, rs_sndstream_acm_driver_enum_callback, rs_sndstream_acm_stream_open,
      rs_sndstream_acm_stream_close, rs_sndstream_acm_convert, rs_sndstream_acm_stream_size, rs_sndstream_acm_stream_size_b,
      rs_sndstream_acm_init, rs_sndstream_acm_close, rs_sndstream_wav_open, rs_sndstream_wav_descend_data, rs_sndstream_wav_read,
      rs_sndstream_wav_close },
};
#ifdef SNDSTREAM_DIFFTEST_CHECK
static void CALLBACK pub_timer_proc_cb(UINT a, UINT b, snd_callback_param c, snd_callback_param d, snd_callback_param e)
{
    snd_timer_proc(a, b, c, d, e);
}
static const side_fns PUBLIC = {
    snd_start_timer, pub_timer_proc_cb, snd_stream_kill_timer, snd_stream_get_writable, snd_stream_fill_acm, snd_stream_fill_pcm,
    snd_stream_fill_silence, snd_stream_stop, snd_stream_rewind, snd_stream_service, snd_stream_find_free, snd_stream_start,
    snd_stream_init, snd_stream_close_all, acm_driver_enum_callback, acm_stream_open, acm_stream_close, acm_convert,
    acm_stream_size, acm_stream_size_b, acm_init, acm_close, wav_open, wav_descend_data, wav_read, wav_close };
#endif
static const side_fns *S;

#ifndef SNDSTREAM_DIFFTEST_CHECK
// The public callbacks: the side under test (the C++ passes them, the Rust reads them from sndstream_cb_*).
void CALLBACK snd_timer_proc(UINT id, UINT msg, snd_callback_param user, snd_callback_param a, snd_callback_param b)
{
    S->timer_proc(id, msg, user, a, b);
}
BOOL CALLBACK acm_driver_enum_callback(HACMDRIVERID id, snd_callback_param inst, DWORD support)
{
    L("enum callback %p %lx", (void *)id, (unsigned long)support);
    BOOL r = S->enum_cb(id, inst, support);
    L("enum callback = %d", r);
    return r;
}
#endif

// ---- the test files -----------------------------------------------------------------------------------------------------------
static std::vector<std::string> g_files;   // paths
static std::vector<int> g_offsets;         // where the RIFF starts in each
static std::vector<int> g_adpcm;           // 1 = MS-ADPCM, 0 = PCM, -1 = broken
static void put32(std::vector<unsigned char> &v, DWORD x) { for (int i = 0; i < 4; i++) v.push_back((unsigned char)(x >> (8 * i))); }
static void put16(std::vector<unsigned char> &v, WORD x) { v.push_back((unsigned char)x); v.push_back((unsigned char)(x >> 8)); }
static std::vector<unsigned char> riff(const void *fmt, DWORD fmt_len, const void *data, DWORD data_len, DWORD fmt_ck_size)
{
    std::vector<unsigned char> v;
    v.insert(v.end(), (const unsigned char *)"RIFF", (const unsigned char *)"RIFF" + 4);
    put32(v, 4 + 8 + fmt_ck_size + (fmt_ck_size & 1) + 8 + data_len + (data_len & 1));
    v.insert(v.end(), (const unsigned char *)"WAVE", (const unsigned char *)"WAVE" + 4);
    v.insert(v.end(), (const unsigned char *)"fmt ", (const unsigned char *)"fmt " + 4);
    put32(v, fmt_ck_size);
    for (DWORD i = 0; i < fmt_ck_size; i++)
        v.push_back(i < fmt_len ? ((const unsigned char *)fmt)[i] : 0);
    if (fmt_ck_size & 1)
        v.push_back(0);
    v.insert(v.end(), (const unsigned char *)"data", (const unsigned char *)"data" + 4);
    put32(v, data_len);
    v.insert(v.end(), (const unsigned char *)data, (const unsigned char *)data + data_len);
    if (data_len & 1)
        v.push_back(0);
    return v;
}
static void add_file(const char *dir, const char *name, const std::vector<unsigned char> &v, int offset, int kind)
{
    std::string p = std::string(dir) + "\\" + name;
    FILE *f = fopen(p.c_str(), "wb");
    if (!f) {
        printf("cannot write %s\n", p.c_str());
        exit(2);
    }
    for (int i = 0; i < offset; i++)
        fputc(0x5a, f);
    fwrite(v.data(), 1, v.size(), f);
    fclose(f);
    g_files.push_back(p);
    g_offsets.push_back(offset);
    g_adpcm.push_back(kind);
}
static std::vector<unsigned char> tone(int samples, int channels, int bits)
{
    std::vector<unsigned char> v;
    unsigned s = 12345;
    for (int i = 0; i < samples * channels; i++) {
        s = s * 1103515245u + 12345u;
        int x = (int)((i % 200) * 300 - 30000) + (int)((s >> 16) & 0x3ff);
        if (bits == 16)
            put16(v, (WORD)(short)x);
        else
            v.push_back((unsigned char)(128 + (x >> 8)));
    }
    return v;
}
// A PCM tone converted to MS-ADPCM with ACM (its own suggested format); empty when no driver can.
static bool make_adpcm(int rate, int channels, int samples, std::vector<unsigned char> &fmt, std::vector<unsigned char> &data)
{
    WAVEFORMATEX pcm = { WAVE_FORMAT_PCM, (WORD)channels, (DWORD)rate, (DWORD)(rate * channels * 2), (WORD)(channels * 2), 16, 0 };
    DWORD maxsz = 0;
    if (acmMetrics(NULL, ACM_METRIC_MAX_SIZE_FORMAT, &maxsz) || maxsz < sizeof(WAVEFORMATEX))
        return false;
    fmt.assign(maxsz, 0);
    WAVEFORMATEX *a = (WAVEFORMATEX *)fmt.data();
    a->wFormatTag = WAVE_FORMAT_ADPCM;
    if (acmFormatSuggest(NULL, &pcm, a, maxsz, ACM_FORMATSUGGESTF_WFORMATTAG))
        return false;
    fmt.resize(18 + a->cbSize);
    HACMSTREAM s;
    if (acmStreamOpen(&s, NULL, &pcm, (WAVEFORMATEX *)fmt.data(), NULL, 0, 0, ACM_STREAMOPENF_NONREALTIME))
        return false;
    std::vector<unsigned char> src = tone(samples, channels, 16);
    DWORD out = 0;
    acmStreamSize(s, (DWORD)src.size(), &out, ACM_STREAMSIZEF_SOURCE);
    data.assign(out + 1024, 0);
    ACMSTREAMHEADER h;
    memset(&h, 0, sizeof h);
    h.cbStruct = sizeof h;
    h.pbSrc = src.data();
    h.cbSrcLength = (DWORD)src.size();
    h.pbDst = data.data();
    h.cbDstLength = (DWORD)data.size();
    bool ok = !acmStreamPrepareHeader(s, &h, 0) && !acmStreamConvert(s, &h, ACM_STREAMCONVERTF_START | ACM_STREAMCONVERTF_END);
    data.resize(ok ? h.cbDstLengthUsed : 0);
    acmStreamUnprepareHeader(s, &h, 0);
    acmStreamClose(s, 0);
    return ok && !data.empty();
}
static void make_files(const char *dir)
{
    // PCM, 16-bit mono 11025 and 8-bit stereo 8000
    std::vector<unsigned char> d = tone(3001, 1, 16);
    WAVEFORMATEX f = { WAVE_FORMAT_PCM, 1, 11025, 22050, 2, 16, 0 };
    add_file(dir, "pcm16.wav", riff(&f, 16, d.data(), (DWORD)d.size(), 16), 0, 0);
    d = tone(2500, 2, 8);
    WAVEFORMATEX f8 = { WAVE_FORMAT_PCM, 2, 8000, 16000, 2, 8, 0 };
    add_file(dir, "pcm8.wav", riff(&f8, 16, d.data(), (DWORD)d.size(), 18), 0, 0);   // an 18-byte fmt chunk
    // MS-ADPCM, mono 11025 (two seconds and a bit) and stereo 8000, one of them inside a bigger file
    std::vector<unsigned char> af, ad;
    if (make_adpcm(11025, 1, 24000, af, ad)) {
        add_file(dir, "adpcm1.wav", riff(af.data(), (DWORD)af.size(), ad.data(), (DWORD)ad.size(), (DWORD)af.size()), 0, 1);
        add_file(dir, "packed.bin", riff(af.data(), (DWORD)af.size(), ad.data(), (DWORD)ad.size(), (DWORD)af.size()), 1000, 1);
        // the extra bytes cut short (cbSize larger than the chunk holds)
        std::vector<unsigned char> v = riff(af.data(), 18, NULL, 0, 18);
        add_file(dir, "adpcm-short.wav", v, 0, -1);
        // the data cut inside a block (37 bytes short of the last one): the converter leaves part of a read unused,
        // and fill_acm seeks back over it (src_used < got)
        DWORD cut = (DWORD)ad.size() > 4000 ? (DWORD)ad.size() - 37 : (DWORD)ad.size();
        add_file(dir, "adpcm-cut.wav", riff(af.data(), (DWORD)af.size(), ad.data(), cut, (DWORD)af.size()), 0, 1);
    } else
        printf("sndstream difftest: no MS-ADPCM converter (ACM): the ADPCM cases are left out\n");
    if (make_adpcm(8000, 2, 9000, af, ad))
        add_file(dir, "adpcm2.wav", riff(af.data(), (DWORD)af.size(), ad.data(), (DWORD)ad.size(), (DWORD)af.size()), 0, 1);
    // broken: not RIFF, RIFF but not WAVE, fmt chunk too small, format tag 3, missing file
    std::vector<unsigned char> v = riff(&f, 16, d.data(), 64, 16);
    v[0] = 'X';
    add_file(dir, "notriff.wav", v, 0, -1);
    v = riff(&f, 16, d.data(), 64, 16);
    v[8] = 'A';
    add_file(dir, "notwave.wav", v, 0, -1);
    add_file(dir, "fmt14.wav", riff(&f, 14, d.data(), 64, 14), 0, -1);
    WAVEFORMATEX f3 = f;
    f3.wFormatTag = 3;
    add_file(dir, "float.wav", riff(&f3, 18, d.data(), 64, 18), 0, -1);
    g_files.push_back(std::string(dir) + "\\missing.wav");
    g_offsets.push_back(0);
    g_adpcm.push_back(-1);
}

// ---- the random cases -----------------------------------------------------------------------------------------------------------
static unsigned long long g_rng;
static unsigned rnd()
{
    g_rng ^= g_rng << 13;
    g_rng ^= g_rng >> 7;
    g_rng ^= g_rng << 17;
    return (unsigned)(g_rng >> 11);
}
static unsigned rnd_n(unsigned n) { return n ? rnd() % n : 0; }

static void dump_state(const char *when)
{
    std::string s;
    char b[256];
    for (int i = 0; i < SND_MAX_STREAMS; i++) {
        const snd_stream_slot &x = snd_streams[i];
        if (!x.flags && x.buffer == -1 && x.channel == -1 && !x.timer && !x.write_pos && !x.silence)
            continue;
        snprintf(b, sizeof b, " s%d:%d,%d,%u,%u,%u,%u,%x", i, x.buffer, x.channel, x.ring_size, x.write_pos, x.timer, x.silence, x.flags);
        s += b;
    }
    for (int i = 0; i < 4; i++) {
        const ds_buffer &d = ds_buffers[i];
        snprintf(b, sizeof b, " b%d:m%d,a%d,f#%llx,p#%llx,%08lx/%lu/%lu,%08lx/%lu/%lu", i, g_mmio.get(d.hmmio), g_acms.get(d.acm_stream),
                 d.format ? fnv(d.format, 18 + (d.format->wFormatTag != 1 ? d.format->cbSize : 0)) : 0ull,
                 d.pcm_format ? fnv(d.pcm_format, 18) : 0ull, (unsigned long)d.data_ck.ckid, (unsigned long)d.data_ck.cksize,
                 (unsigned long)d.data_ck.dwDataOffset, (unsigned long)d.riff_ck.ckid, (unsigned long)d.riff_ck.cksize,
                 (unsigned long)d.riff_ck.dwDataOffset);
        s += b;
    }
    snprintf(b, sizeof b, " acm:%d,r%d,%p,%s ring#%llx", acm_initialized, g_drv.get(acm_driver_handle), (void *)acm_driver_id,
             acm_dll ? "dll" : "-", g_dsb.ring.empty() ? 0ull : fnv(g_dsb.ring.data(), g_dsb.size));
    s += b;
    L("[%s]%s", when, s.c_str());
}

static void reset_world()
{
#ifdef SNDSTREAM_DIFFTEST_CHECK
    EnterCriticalSection(&snd_stream_lock);
#endif
    g_log.clear();
    g_mmio.reset();
    g_acms.reset();
    g_drv.reset();
    g_mem.reset();
    g_calls = 0;
    g_timer_next = 1;
    memset(snd_streams, 0, sizeof snd_streams);
    memset(ds_buffers, 0, sizeof ds_buffers);
    for (int i = 0; i < DS_MAX_CHANNELS; i++) {
        ds_channels[i].pdsb = NULL;
        ds_channels[i].stream = -1;
    }
    acm_initialized = false;
    acm_driver_id = NULL;
    acm_driver_handle = NULL;
    acm_dll = NULL;
    g_dsb.ring.clear();
    g_dsb.size = 0;
    g_dsb.play = 0;
#ifdef SNDSTREAM_DIFFTEST_CHECK
    LeaveCriticalSection(&snd_stream_lock);
#endif
}
static void free_formats(WAVEFORMATEX **f, WAVEFORMATEX **p)
{
    if (*f)
        free(*f);
    if (*p)
        free(*p);
    *f = *p = NULL;
}

// Case kind 0: a wave file opened, read in pieces, rewound, closed.
static void case_wav()
{
    int k = rnd_n((unsigned)g_files.size());
    HMMIO h = NULL;
    WAVEFORMATEX *fmt = NULL, *pcm = NULL;
    MMCKINFO riffck, data;
    memset(&riffck, 0, sizeof riffck);
    memset(&data, 0, sizeof data);
    int r = S->wav_open(g_files[k].c_str(), g_offsets[k], &h, &fmt, &pcm, &riffck);
    L("wav_open %d = %d m%d f#%llx p#%llx %08lx %lu %08lx %lu", k, r, g_mmio.get(h),
      fmt ? fnv(fmt, 18 + (fmt->wFormatTag != 1 ? fmt->cbSize : 0)) : 0ull, pcm ? fnv(pcm, 18) : 0ull, (unsigned long)riffck.ckid,
      (unsigned long)riffck.cksize, (unsigned long)riffck.fccType, (unsigned long)riffck.dwDataOffset);
    if (r == 0) {
        static BYTE dest[70000];
        int steps = 1 + rnd_n(8);
        for (int i = 0; i < steps; i++) {
            if (i == 0 || rnd_n(4) == 0) {
                int d = S->descend(&h, &data, &riffck);
                L("wav_descend_data = %d %08lx %lu %lu", d, (unsigned long)data.ckid, (unsigned long)data.cksize, (unsigned long)data.dwDataOffset);
            }
            UINT n = rnd_n(4) == 0 ? rnd_n(70000) : rnd_n(9000), got = 77;
            memset(dest, 0xcd, sizeof dest);
            int rr = S->wav_read(h, n, dest, &data, &got);
            L("wav_read %u = %d %u %lu #%llx", n, rr, got, (unsigned long)data.cksize, fnv(dest, sizeof dest));
        }
    }
    S->wav_close(&h);
    S->wav_close(&h);
    L("wav_close m%d", g_mmio.get(h));
    free_formats(&fmt, &pcm);
}

static int pick_adpcm()
{
    int n = 0, idx[16];
    for (size_t i = 0; i < g_files.size(); i++)
        if (g_adpcm[i] == 1)
            idx[n++] = (int)i;
    return n ? idx[rnd_n(n)] : -1;
}

// Case kind 1: the converter: init, open on a file's format, sizes, converts of read pieces, close.
static void case_acm()
{
    if (rnd_n(3) == 0)
        L("acm_init = %d", S->acm_init());
    if (rnd_n(5) == 0) {
        DWORD du = 1, su = 2;
        static unsigned char src[64], dst[256];
        L("acm_convert (before) = %d %lu %lu", S->convert(NULL, src, 64, dst, 256, &du, &su), (unsigned long)du, (unsigned long)su);
    }
    int k = pick_adpcm();
    if (k < 0)
        return;
    HMMIO h = NULL;
    WAVEFORMATEX *fmt = NULL, *pcm = NULL;
    MMCKINFO riffck, data;
    memset(&riffck, 0, sizeof riffck);
    memset(&data, 0, sizeof data);
    int r = S->wav_open(g_files[k].c_str(), g_offsets[k], &h, &fmt, &pcm, &riffck);
    L("wav_open = %d", r);
    if (r == 0 && S->descend(&h, &data, &riffck) == 0) {
        WAVEFORMATEX dst;
        memset(&dst, 0x11, sizeof dst);
        HACMSTREAM hs = NULL;
        int bits = rnd_n(4) == 0 ? 8 : 16;
        int o = S->acm_open(fmt, &dst, &hs, bits);
        L("acm_stream_open %d = %d a%d #%llx", bits, o, g_acms.get(hs), fnv(&dst, sizeof dst));
        if (o == 0) {
            int steps = 1 + rnd_n(6);
            for (int i = 0; i < steps; i++) {
                DWORD n = rnd_n(20000);
                L("acm_stream_size %lu = %d", (unsigned long)n, S->size(hs, n));
                L("acm_stream_size_b %lu = %d", (unsigned long)n, S->size_b(hs, n));
                static BYTE src[40000], out[200000];
                UINT got = 0;
                int rr = S->wav_read(h, rnd_n(sizeof src), src, &data, &got);
                DWORD du = 0x55, su = 0x66;
                memset(out, 0, sizeof out);
                DWORD dl = rnd_n(3) == 0 ? rnd_n(sizeof out) : (DWORD)sizeof out;
                int c = S->convert(hs, src, got, out, dl, &du, &su);
                L("wav_read %d %u; acm_convert %lu = %d %lu %lu #%llx", rr, got, (unsigned long)dl, c, (unsigned long)du,
                  (unsigned long)su, fnv(out, sizeof out));
            }
            L("acm_stream_close = %d", S->acm_close_stream(hs));
        }
    }
    S->wav_close(&h);
    free_formats(&fmt, &pcm);
}

// Case kind 2: the enumeration callback alone, with the real driver ids and random support bits.
static std::vector<HACMDRIVERID> g_ids;
static BOOL CALLBACK collect(HACMDRIVERID id, DWORD_PTR, DWORD) { g_ids.push_back(id); return TRUE; }
static void case_enum()
{
    if (g_ids.empty())
        return;
    int n = 1 + rnd_n(4);
    for (int i = 0; i < n; i++) {
        HACMDRIVERID id = g_ids[rnd_n((unsigned)g_ids.size())];
        DWORD support = (rnd() & 0x1f) | (rnd_n(3) == 0 ? ACMDRIVERDETAILS_SUPPORTF_DISABLED : 0);
        acm_driver_id = (HACMDRIVERID)(rnd_n(2) ? (HACMDRIVERID)0x1234 : NULL);
        BOOL b = S->enum_cb(id, rnd_n(3), support);
        L("enum_cb %p %lx = %d id %p", (void *)id, (unsigned long)support, b, (void *)acm_driver_id);
    }
}

// Case kind 3: a stream: the buffer opened as ds_stream_open does, started, serviced by the timer callback with a
// scripted play cursor, the stream functions also called directly, stopped, closed.
#ifdef SNDSTREAM_DIFFTEST_CHECK
static const bool g_check = true;
#else
static const bool g_check = false;
#endif
static void case_stream()
{
    if (!g_check)
        S->init();
    dump_state("init");
    int k = rnd_n(3) ? pick_adpcm() : (int)rnd_n(2);   // mostly MS-ADPCM, else one of the two PCM files
    if (k < 0)
        k = 0;
    int b = rnd_n(4), c = rnd_n(4);
    ds_buffer *B = &ds_buffers[b];
    B->hash = 1;
    int r = S->wav_open(g_files[k].c_str(), g_offsets[k], &B->hmmio, &B->format, &B->pcm_format, &B->riff_ck);
    L("wav_open = %d", r);
    if (r == 0)
        L("wav_descend_data = %d", S->descend(&B->hmmio, &B->data_ck, &B->riff_ck));
    if (r == 0 && B->format->wFormatTag == WAVE_FORMAT_ADPCM)
        L("acm_stream_open = %d", S->acm_open(B->format, B->pcm_format, &B->acm_stream, B->pcm_format->wBitsPerSample));
    if (r == 0) {
#ifdef SNDSTREAM_DIFFTEST_CHECK
        EnterCriticalSection(&snd_stream_lock);
#endif
        g_dsb.size = B->pcm_format->nAvgBytesPerSec * 2;
        g_dsb.ring.assign(g_dsb.size + SND_ACM_OUT_SIZE + 64, 0x3c);
        g_dsb.play = 0;
#ifdef SNDSTREAM_DIFFTEST_CHECK
        LeaveCriticalSection(&snd_stream_lock);
        IDirectSoundBuffer *dsb = g_dsb_proxy;
#else
        IDirectSoundBuffer *dsb = &g_dsb;
#endif
        ds_channels[c].pdsb = dsb;
        bool looping = rnd_n(2);
        unsigned busy = rnd_n(8);   // other streams hold slots already: none, the first, all but the last, all
        int nbusy = busy == 0 ? 1 : busy == 1 ? SND_MAX_STREAMS - 1 : busy == 2 ? SND_MAX_STREAMS : 0;
        for (int k = 0; k < nbusy; k++)
            snd_streams[k].flags = SND_STREAM_USED;
        L("find_free = %d", S->find_free());
        int i = S->start(b, c, looping);
        L("start %d %d %d = %d", b, c, looping, i);
        dump_state("start");
        int steps = 5 + rnd_n(60);
        for (int t = 0; t < steps && i >= 0; t++) {
            unsigned op = rnd_n(100);
            // a stream the service stopped (four rings of silence) has no channel or buffer: the direct calls would
            // read ds_channels[-1] / ds_buffers[-1] in both sides alike; only the timer and stop / restart then
            if (!(snd_streams[i].flags & SND_STREAM_USED) && op >= 70 && op < 92)
                op = 0;
            if (g_check && rnd_n(25) == 0)
                Sleep(300);   // the real timer fires: snd_timer_proc compared on the timer's thread meanwhile
            if (op < 70) {
                g_dsb.play = g_dsb.size ? (g_dsb.play + rnd_n(g_dsb.size / 2 + 1)) % g_dsb.size : 0;
                S->timer_proc(1, 0, (snd_callback_param)i, 0, 0);
            } else if (op < 75) {
                L("get_writable = %u", S->get_writable(i));
            } else if (op < 79) {
                unsigned w = 99;
                int rr = S->fill_acm(i, rnd_n(g_dsb.size + 1), &w);
                L("fill_acm = %d %u", rr, w);
            } else if (op < 83) {
                unsigned w = 99;
                int rr = S->fill_pcm(i, rnd_n(g_dsb.size + 1), &w);
                L("fill_pcm = %d %u", rr, w);
            } else if (op < 87) {
                L("fill_silence = %d", S->fill_silence(i, rnd_n(g_dsb.size + 1)));
            } else if (op < 90) {
                L("rewind = %d", S->rewind(i));
            } else if (op < 92) {
                S->service(i);
            } else if (op < 94) {
                S->kill_timer(&snd_streams[i]);
            } else if (op < 96) {
                MMRESULT id = S->start_timer(250, i);
                L("start_timer = %u", id);
                if (g_check && id)
                    timeKillEvent(id);   // a real timer in check mode: not left running
            } else {
                bool null_buf = rnd_n(3) == 0;   // snd_stream_stop checks the channel's buffer (the service does not)
                if (null_buf)
                    ds_channels[c].pdsb = NULL;
                S->stop(i);
                ds_channels[c].pdsb = dsb;
                dump_state("stop");
                if (rnd_n(2)) {
                    i = S->start(b, c, !looping);
                    L("restart = %d", i);
                } else {
                    i = -1;   // the direct fill calls would read ds_channels[-1], as the C++ does: not tested
                }
            }
            dump_state("step");
        }
        if (g_check && i >= 0)
            S->stop(i);
    }
    if (!g_check)
        S->close_all();
    dump_state("close_all");
    if (B->acm_stream)
        L("acm_stream_close = %d", S->acm_close_stream(B->acm_stream));
    S->wav_close(&B->hmmio);
    free_formats(&B->format, &B->pcm_format);
}

static void run_case(unsigned long long seed)
{
    g_rng = seed * 0x9e3779b97f4a7c15ull + 1;
    unsigned kind = rnd_n(10);
    g_fail_at = rnd_n(3) == 0 ? -1 : (int)rnd_n(kind >= 6 ? 400 : 60);
    if (kind < 3)
        case_wav();
    else if (kind < 5)
        case_acm();
    else if (kind < 6)
        case_enum();
    else
        case_stream();
    S->acm_close();
    dump_state("end");
}

int main(int argc, char **argv)
{
    int cases = argc > 1 ? atoi(argv[1]) : 2000;
    unsigned long long seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    const char *dir = argc > 3 ? argv[3] : ".";
    make_files(dir);
    acmDriverEnum(collect, 0, ACM_DRIVERENUMF_DISABLED);
#ifdef SNDSTREAM_DIFFTEST_CHECK
    // The check mode itself: every call to the glue's public names is compared (the C++ first, its device calls
    // recorded by the shims, the Rust replayed); the real multimedia timers call snd_timer_proc on their own thread.
    IDirectSound *dev = NULL;
    ds_shim_DirectSoundCreate(NULL, &dev, NULL);
    DSBUFFERDESC desc;
    memset(&desc, 0, sizeof desc);
    desc.dwSize = sizeof desc;
    void *bp = NULL;
    ds_shim_ds_create_sound_buffer(dev, &desc, &bp, NULL);
    g_dsb_proxy = (IDirectSoundBuffer *)bp;
    rust_sndstream_frame();   // the banner, and the report at exit
    S = &PUBLIC;
    S->init();
    for (int n = 0; n < cases; n++) {
        reset_world();
        run_case(seed * 100000 + n);
    }
    S->close_all();
    printf("sndstream difftest (check mode): %d cases, %d files, %ld differences logged\n", cases, (int)g_files.size(),
           (long)g_differs);
    return 0;
#endif
    InitializeCriticalSection(&snd_stream_lock);   // the sides' init / close_all delete and make it again
    int diffs = 0;
    for (int n = 0; n < cases; n++) {
        std::string logs[2];
        for (int side = 0; side < 2; side++) {
            g_side = side;
            S = &SIDES[side];
            reset_world();
            run_case(seed * 100000 + n);
            logs[side] = g_log;
        }
        if (logs[0] != logs[1]) {
            if (diffs++ < 5) {
                size_t o = 0;
                while (o < logs[0].size() && o < logs[1].size() && logs[0][o] == logs[1][o])
                    o++;
                size_t ls = logs[0].rfind('\n', o ? o - 1 : 0);
                ls = ls == std::string::npos ? 0 : ls + 1;
                printf("case %d differs at line:\n  cpp: %.300s\n  rs:  %.300s\n", n, logs[0].substr(ls, logs[0].find('\n', ls) - ls).c_str(),
                       logs[1].substr(ls, logs[1].find('\n', ls) - ls).c_str());
            }
        }
    }
    printf("sndstream difftest: rust calls:");
    static const char *const names[RS_SNDSTREAM_COUNT] = {
        "snd_start_timer", "snd_timer_proc", "snd_stream_kill_timer", "snd_stream_get_writable", "snd_stream_fill_acm",
        "snd_stream_fill_pcm", "snd_stream_fill_silence", "snd_stream_stop", "snd_stream_rewind", "snd_stream_service",
        "snd_stream_find_free", "snd_stream_start", "snd_stream_init", "snd_stream_close_all", "acm_driver_enum_callback",
        "acm_stream_open", "acm_stream_close", "acm_convert", "acm_stream_size", "acm_stream_size_b", "acm_init", "acm_close",
        "wav_open", "wav_descend_data", "wav_read", "wav_close" };
    for (int i = 0; i < RS_SNDSTREAM_COUNT; i++)
        printf(" %s=%llu", names[i], rs_sndstream_counters[i]);
    printf("\nsndstream difftest: %d cases, %d files, %d differences\n", cases, (int)g_files.size(), diffs);
    return diffs ? 1 : 0;
}
