// The differential test of the Rust port's sound_lib module (2026-12-17, round 9; src/rust/notes/sound_lib.md): the 53
// public ported functions of vsdk/unnamed_snd_0x5204c0.cpp and vsdk/unnamed_eax_0x521e40.cpp (snd_params_equal, the
// unit's static, is reached through snd_get_handle) on random sound states, the C++ reference body
// (sound_lib_cpp_<name>, the units compiled with RUST_SOUND_LIB) against the Rust export (rs_sound_lib_<name>), with
// stand-ins for the DirectSound layer, the files, the parser, the command line, the vector maths and a fake EAX
// property set. Each stand-in logs its call (an id and its arguments: numbers, float bits, string contents, vector
// components) and answers from a hash of the case seed and the call's position in the log, so two sides that make the
// same calls in the same order get the same answers and any other order shows. The two functions left in C++
// (snd_load, snd_file_exists) run on both sides with their stand-ins. After each side the log, the result and the
// state (sounds[], the listener, the group volumes, the flags, EAX's globals, the out values, the first 0x140 bytes of
// string_buffer, the file eax_save_props wrote) are kept; the state is written back before the other side runs.
// Built and run by tools/rust-sound_lib-difftest.mjs. Not original code; no game files.
//
//   sound_lib-difftest.exe CASES SEED DIR
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include "vsdk/snd/snd.h"
#include "vsdk/snd/ds.h"
#include "vsdk/os/cmdline.h"
#include "vsdk/vfile/file.h"
#include "vsdk/parse/parse.h"
#include "vsdk/math/ix.h"
#include "engine/rust/sound_lib_rust.h"
#include <stdarg.h>

#ifdef RUST_SOUND_LIB_CHECK
// The check-mode test (--check): the "Rust" side calls the glue's public names instead (the check: the C++ body with
// its world calls made and recorded, then the Rust replaying them), against the C++ body alone. The two logs must be
// the same (each world call made once), the states and results too, and the glue must log no "differs" line.
// ---- the bodies (renamed in their units by modern/sound_trace.h) -------------------------------------------------
int  cpp_snd_init(HWND hwnd, int rate, int bits, int channels, bool use_ds3d, bool use_eax, bool no_sound, bool dsinit);
int  cpp_snd_get_handle(const char *name, float min_range, float volume, float rolloff, int group, bool from_start);
int  cpp_snd_load(int handle, bool streamed);
void cpp_snd_unload(int handle);
void cpp_snd_free(int handle);
void cpp_snd_level_page_in();
void cpp_snd_level_release();
int  cpp_snd_play(int handle, float volume, float pan, int a, int unused);
int  cpp_snd_play_looping(int handle, float volume, float pan, int a, int unused);
int  cpp_snd_play_streamed(int handle, float volume, float pan);
int  cpp_snd_play_streamed_looping(int handle, float volume, float pan);
int  cpp_snd_play_3d(int handle, const vector3 *pos, bool looping, int a, int unused);
void cpp_snd_stop(int sig);
void cpp_snd_stop_all();
void cpp_snd_stop_fade(int sig, int ms);
bool cpp_snd_is_playing(int sig);
void cpp_snd_set_volume(int sig, float volume);
void cpp_snd_set_volume_in_group(int handle, int sig, float volume);
void cpp_snd_set_pan(int sig, float pan);
void cpp_snd_set_frequency(int sig, int freq);
int  cpp_snd_get_frequency(int sig, unsigned int *freq);
void cpp_snd_set_group(int handle, int group);
void cpp_snd_set_group_volume(int group, float volume);
int  cpp_snd_get_num_playing_channels();
void cpp_snd_change_listener(vector3 *pos, vector3 *vel, matrix *orient);
void cpp_snd_do_frame();
void cpp_snd_pause_all(int a, int b);
void cpp_snd_unpause_all();
float cpp_snd_calc_volume_3d(int handle, const vector3 *pos, float scale);
float cpp_sound_emitter_calc_volume(int handle, const vector3 *a, const vector3 *b, float scale);
float cpp_snd_calc_pan(const vector3 *pos);
float cpp_sound_emitter_calc_pan(const vector3 *a, const vector3 *b);
int  cpp_sound_emitter_calc_doppler(int freq, const vector3 *pos, const vector3 *vel);
int  cpp_sound_emitter_calc_doppler_segment(int freq, const vector3 *a, const vector3 *b, const vector3 *vel);
bool cpp_snd_is_eax_enabled();
void cpp_snd_restore_reverb();
void cpp_snd_mute_reverb();
void cpp_snd_set_eax_environment(const char *name);
void cpp_eax_mute_reverb();
void cpp_eax_restore_reverb();
int  cpp_eax_save_props(const char *filename);
int  cpp_eax_load_props(const char *filename);
void cpp_eax_set_listener_props(EAXLISTENERPROPERTIES *props);
#define rs_sound_lib_snd_init cpp_snd_init
#define rs_sound_lib_snd_get_handle cpp_snd_get_handle
#define rs_sound_lib_snd_unload cpp_snd_unload
#define rs_sound_lib_snd_free cpp_snd_free
#define rs_sound_lib_snd_level_page_in cpp_snd_level_page_in
#define rs_sound_lib_snd_level_release cpp_snd_level_release
#define rs_sound_lib_snd_play cpp_snd_play
#define rs_sound_lib_snd_play_looping cpp_snd_play_looping
#define rs_sound_lib_snd_play_streamed cpp_snd_play_streamed
#define rs_sound_lib_snd_play_streamed_looping cpp_snd_play_streamed_looping
#define rs_sound_lib_snd_play_3d cpp_snd_play_3d
#define rs_sound_lib_snd_stop cpp_snd_stop
#define rs_sound_lib_snd_stop_all cpp_snd_stop_all
#define rs_sound_lib_snd_stop_fade cpp_snd_stop_fade
#define rs_sound_lib_snd_is_playing cpp_snd_is_playing
#define rs_sound_lib_snd_set_volume cpp_snd_set_volume
#define rs_sound_lib_snd_set_pan cpp_snd_set_pan
#define rs_sound_lib_snd_set_frequency cpp_snd_set_frequency
#define rs_sound_lib_snd_get_frequency cpp_snd_get_frequency
#define rs_sound_lib_snd_set_group_volume cpp_snd_set_group_volume
#define rs_sound_lib_snd_change_listener cpp_snd_change_listener
#define rs_sound_lib_snd_do_frame cpp_snd_do_frame
#define rs_sound_lib_snd_pause_all cpp_snd_pause_all
#define rs_sound_lib_snd_unpause_all cpp_snd_unpause_all
#define rs_sound_lib_snd_calc_volume_3d cpp_snd_calc_volume_3d
#define rs_sound_lib_sound_emitter_calc_volume cpp_sound_emitter_calc_volume
#define rs_sound_lib_snd_calc_pan cpp_snd_calc_pan
#define rs_sound_lib_sound_emitter_calc_pan cpp_sound_emitter_calc_pan
#define rs_sound_lib_sound_emitter_calc_doppler cpp_sound_emitter_calc_doppler
#define rs_sound_lib_sound_emitter_calc_doppler_segment cpp_sound_emitter_calc_doppler_segment
#define rs_sound_lib_snd_is_eax_enabled cpp_snd_is_eax_enabled
#define rs_sound_lib_snd_set_eax_environment cpp_snd_set_eax_environment
#define rs_sound_lib_eax_mute_reverb cpp_eax_mute_reverb
#define rs_sound_lib_eax_restore_reverb cpp_eax_restore_reverb
#define rs_sound_lib_eax_save_props cpp_eax_save_props
#define rs_sound_lib_eax_load_props cpp_eax_load_props
#define rs_sound_lib_eax_set_listener_props cpp_eax_set_listener_props
#define rs_sound_lib_snd_init_sounds snd_init_sounds
#define rs_sound_lib_snd_init_group_volumes snd_init_group_volumes
#define rs_sound_lib_snd_close snd_close
#define rs_sound_lib_snd_get_volume snd_get_volume
#define rs_sound_lib_snd_get_format snd_get_format
#define rs_sound_lib_snd_get_sound snd_get_sound
#define rs_sound_lib_snd_get_sound_info snd_get_sound_info
#define rs_sound_lib_sounds_parse_entry sounds_parse_entry
#define rs_sound_lib_snd_is_ds3d_enabled snd_is_ds3d_enabled
#define rs_sound_lib_snd_calc_rolloff snd_calc_rolloff
#define rs_sound_lib_eax_set_environment eax_set_environment
#define rs_sound_lib_eax_set_environment_by_name eax_set_environment_by_name
#define rs_sound_lib_eax_close eax_close
#define rs_sound_lib_eax_init eax_init
#define rs_sound_lib_eax_buffer_init eax_buffer_init
#define rs_sound_lib_eax_get_listener_props eax_get_listener_props
static long glue_differs;
void exp_log(const char *fmt, ...)
{
    char b[1200];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(b, sizeof b, fmt, ap);
    va_end(ap);
    if (strstr(b, " differs ")) {
        if (glue_differs < 5)
            printf("  glue: %s\n", b);
        glue_differs++;
    }
}
extern "C" int ds_shim_mode(void) { return 0; }
#endif

char string_buffer[0x1000];
extern const GUID IID_IKsPropertySet = { 0x31efac30, 0x515c, 0x11d0, { 0xa9, 0xaa, 0x00, 0xaa, 0x00, 0x61, 0xbe, 0x93 } };

// ---- The call log and the answers ----------------------------------------------------------------------------------

static uint64_t case_seed;
static int call_no;
static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
static uint64_t ans(int id) { return mix(case_seed * 0x9e3779b97f4a7c15ull + (uint64_t)call_no * 1000003u + (uint64_t)id); }
static int ans_int(int id, int n) { return (int)(ans(id) % (uint64_t)n); }
static bool ans_bool(int id, int pct) { return (int)(ans(id) % 100) < pct; }

#define LOG_MAX 4096
struct log_t {
    int n;
    uint64_t v[LOG_MAX];
};
static log_t *cur_log;
static void lg(uint64_t x)
{
    if (cur_log && cur_log->n < LOG_MAX)
        cur_log->v[cur_log->n++] = x;
}
static uint64_t fb(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }
static uint64_t sh(const char *s)
{
    if (!s)
        return 0x5a5a;
    uint64_t h = 1469598103934665603ull;
    for (; *s; s++)
        h = (h ^ (unsigned char)*s) * 1099511628211ull;
    return h;
}
static uint64_t bh(const void *p, size_t n)
{
    uint64_t h = 1469598103934665603ull;
    for (size_t i = 0; i < n; i++)
        h = (h ^ ((const unsigned char *)p)[i]) * 1099511628211ull;
    return h;
}
static void lv(const vector3 *v)
{
    if (!v) { lg(0xdead); return; }
    lg(fb(v->x)); lg(fb(v->y)); lg(fb(v->z));
}
static void call(int id) { lg(0x1000 + id); call_no++; }

static const float fpool[] = { 0.0f, 1.0f, 0.5f, -0.5f, 2.0f, 0.25f, 0.75f, 1.75f, -1.0f, 3.0f, 0.1f, 10.0f, 1e-7f,
                               100.0f, -0.0f, 0.999999f, 1.000001f, 0.33333334f };
static float ans_f(int id)
{
    int k = ans_int(id, 24);
    if (k < (int)(sizeof fpool / sizeof fpool[0]))
        return fpool[k];
    return (float)((int64_t)(ans(id + 77) % 2000001) - 1000000) / 1000.0f;
}

// ---- The stand-ins: the DirectSound layer ----------------------------------------------------------------------------

int ds_init(HWND hwnd, int rate, int bits, int channels, bool use_ds3d, bool use_eax, bool dsinit)
{
    call(1); lg((uintptr_t)hwnd); lg(rate); lg(bits); lg(channels); lg(use_ds3d); lg(use_eax); lg(dsinit);
    return ans_bool(1, 20) ? -1 : 0;
}
void ds_close() { call(2); }
int ds3d_update_listener(const vector3 *pos, const vector3 *vel, const matrix *orient)
{
    call(3); lv(pos); lv(vel); lv(&orient->rvec); lv(&orient->uvec); lv(&orient->fvec);
    return ans_int(2, 3) - 1;
}
void ds_do_frame() { call(4); }
void ds_pause_all(int all) { call(5); lg(all); }
void ds_unpause_all() { call(6); }
int ds_load_buffer(const char *name, const char *path, int offset, int group, bool streamed)
{
    call(7); lg(sh(name)); lg(sh(path)); lg(offset); lg(group); lg(streamed);
    return ans_bool(3, 20) ? -1 : ans_int(4, 300);
}
void ds_unload_buffer(int buffer) { call(8); lg(buffer); }
int ds_play(int buffer, float volume, float pan, int looping, int a)
{
    call(9); lg(buffer); lg(fb(volume)); lg(fb(pan)); lg(looping); lg(a);
    return ans_int(5, 100) - 10;
}
int ds_play_streamed(int buffer, float volume, float pan, bool looping, float priority)
{
    call(10); lg(buffer); lg(fb(volume)); lg(fb(pan)); lg(looping); lg(fb(priority));
    return ans_int(6, 100) - 10;
}
int ds_play_3d(int buffer, const vector3 *pos, const vector3 *vel, float min_range, float max_range, float volume,
               bool looping, int a)
{
    call(11); lg(buffer); lv(pos); lv(vel); lg(fb(min_range)); lg(fb(max_range)); lg(fb(volume)); lg(looping); lg(a);
    return ans_int(7, 100) - 10;
}
void ds_stop(int sig) { call(12); lg(sig); }
void ds_stop_all() { call(13); }
void ds_stop_fade(int sig, int ms) { call(14); lg(sig); lg(ms); }
bool ds_is_playing(int sig) { call(15); lg(sig); return ans_bool(8, 50); }
void ds_set_volume(int sig, float volume) { call(16); lg(sig); lg(fb(volume)); }
void ds_set_pan(int sig, float pan) { call(17); lg(sig); lg(fb(pan)); }
void ds_set_frequency(int sig, unsigned int freq) { call(18); lg(sig); lg(freq); }
int ds_get_frequency(int sig, unsigned int *freq)
{
    call(19); lg(sig);
    if (ans_bool(9, 30))
        return -1;   // the 64-bit build's GetFrequency failure: *freq is not written
    *freq = (unsigned)ans_int(10, 50000);
    return 0;
}
void ds_get_format(int buffer, int *rate, int *bits, int *channels)
{
    call(20); lg(buffer);
    if (ans_bool(11, 20))
        return;
    *rate = 11025 << ans_int(12, 3);
    *bits = 8 << ans_int(13, 2);
    *channels = 1 + ans_int(14, 2);
}
void ds_set_group_volume(int group, float volume) { call(21); lg(group); lg(fb(volume)); }
int ds_get_num_playing_channels() { call(22); return ans_int(15, 16); }
bool ds_is_ds3d_enabled() { call(23); return ans_bool(16, 40); }
bool ds_is_eax_enabled() { call(24); return ans_bool(17, 40); }
float ds_estimate_duration(int buffer) { call(25); lg(buffer); return ans_f(18); }
void ds_set_eax_environment(const char *name) { call(26); lg(sh(name)); }
void ds_disable_eax() { call(28); }
int sound_emitters_init() { call(29); return 0; }

// ---- The fake EAX property set and a buffer ----------------------------------------------------------------------------

struct fake_ps : IKsPropertySet {
    HRESULT __stdcall QueryInterface(const GUID &, void **out) { call(40); *out = this; return 0; }
    ULONG __stdcall AddRef() { call(41); return 2; }
    ULONG __stdcall Release() { call(42); return 1; }
    HRESULT __stdcall Get(const GUID &set, ULONG id, void *inst, ULONG inst_len, void *data, ULONG data_len, ULONG *returned)
    {
        call(43); lg(bh(&set, sizeof set)); lg(id); lg((uintptr_t)inst); lg(inst_len); lg(data_len);
        if (ans_bool(19, 15))
            return (HRESULT)0x80004005;   // E_FAIL: nothing written
        uint32_t v = (uint32_t)ans(20);
        if (data && data_len >= 4)
            memcpy(data, &v, 4);
        if (returned)
            *returned = 4;
        return 0;
    }
    HRESULT __stdcall Set(const GUID &set, ULONG id, void *inst, ULONG inst_len, void *data, ULONG data_len)
    {
        call(44); lg(bh(&set, sizeof set)); lg(id); lg((uintptr_t)inst); lg(inst_len); lg(data_len);
        lg(data ? bh(data, data_len) : 0);
        return ans_bool(21, 15) ? (HRESULT)0x80004005 : 0;
    }
    HRESULT __stdcall QuerySupport(const GUID &set, ULONG id, ULONG *support)
    {
        call(45); lg(bh(&set, sizeof set)); lg(id);
        *support = (ULONG)ans_int(22, 4);
        return ans_bool(23, 15) ? (HRESULT)0x80004005 : 0;
    }
};
static fake_ps the_ps;
IKsPropertySet *ds_eax_property_set;   // the ds layer's (eax_init's check reads it)
IKsPropertySet *ds_get_eax_property_set() { call(27); return ds_eax_property_set; }

struct fake_buffer : IUnknown {
    HRESULT __stdcall QueryInterface(REFIID, void **out)
    {
        call(46);
        *out = (IKsPropertySet *)&the_ps;
        return ans_bool(25, 20) ? (HRESULT)0x80004002 : 0;
    }
    ULONG __stdcall AddRef() { call(47); return 2; }
    ULONG __stdcall Release() { call(48); return 1; }
};
static fake_buffer the_buffer;

// ---- The stand-ins: files, the parser, the command line, the maths ------------------------------------------------------
// These are not world calls: the check runs them on both sides (a read, the maths, a parse whose cursor the glue puts
// back). So they answer from their arguments (and the case), never from the call's place, and are logged only by the
// plain test (in --check one log must hold each world call once).
#ifdef RUST_SOUND_LIB_CHECK
#define PURE(id) ((void)0)
#define PURE_OFF 1
#define PLG(x) ((void)0)
#else
#define PURE(id) call(id)
#define PURE_OFF 0
#define PLG(x) lg(x)
#endif
static uint64_t pans(uint64_t h, int id) { return mix(case_seed ^ (h * 0x9e3779b97f4a7c15ull) ^ (uint64_t)id * 1000003u); }
static uint64_t vh(const vector3 *v) { return bh(v, sizeof *v); }

File::File() {}
File::~File() {}
bool File::find(const char *name, int path_id) { PURE(50); PLG(sh(name)); PLG(path_id); return pans(sh(name), 26) % 100 >= 15; }
static char full_path_buf[64];
char *File::get_full_path()
{
    PURE(51);
    snprintf(full_path_buf, sizeof full_path_buf, "data\\pack%d.vpp", (int)(pans(0, 27) % 9));
    return full_path_buf;
}
bool File::get_packfile_path(char *out, int *offset, int max)
{
    PURE(52); PLG(sh(out)); PLG(*offset); PLG(max);
    uint64_t h = sh(out);
    if (pans(h, 28) % 2) {
        *offset = (int)(pans(h, 29) % 100000);
        snprintf(out, max, "data\\sounds%d.vpp", (int)(pans(h, 30) % 3));
        return true;
    }
    return false;
}
int File::size(const char *name, int path_id) { PURE(53); PLG(sh(name)); PLG(path_id); return (int)(pans(sh(name), 31) % 100000); }
CmdLineParam::CmdLineParam(const char *, const char *, bool) {}
CmdLineParam::~CmdLineParam() {}
bool CmdLineParam::found() { PURE(54); return pans(0, 32) % 100 < 20; }
TextFile::TextFile() {}
TextFile::~TextFile() {}
// The parser's position is its line field (the TextFile object, which the glue snapshots).
int TextFile::ParseString(char *dest, int size, char open_quote, char close_quote)
{
    PURE(55); PLG(size); PLG(open_quote); PLG(close_quote);
    static const char *const names[] = { "a.wav", "ambient\\wind.wav", "B.WAV", "", "voice\\x.wav", "c.wav" };
    snprintf(dest, size, "%s", names[pans((uint64_t)line++, 33) % 6]);
    return (int)strlen(dest);
}
float TextFile::ParseFloat()
{
    PURE(56);
    uint64_t h = pans((uint64_t)line++, 34);
    int k = (int)(h % 24);
    if (k < (int)(sizeof fpool / sizeof fpool[0]))
        return fpool[k];
    return (float)((int64_t)((h >> 8) % 2000001) - 1000000) / 1000.0f;
}
float vector3_normalized_dir(vector3 *out, const vector3 *a, const vector3 *b)
{
    PURE(57); if (!PURE_OFF) { lv(a); lv(b); }
    out->x = a->x - b->x; out->y = a->y - b->y; out->z = a->z - b->z;
    float l = sqrtf(out->x * out->x + out->y * out->y + out->z * out->z);
    if (l > 0) { out->x /= l; out->y /= l; out->z /= l; }
    return l;
}
float ix_point_linesegment(const vector3 *p, const vector3 *a, const vector3 *b, vector3 *closest)
{
    PURE(58); if (!PURE_OFF) { lv(p); lv(a); lv(b); }
    // The answer picks a, b or their midpoint (or the listener itself): enough for the branches.
    int k = (int)(pans(vh(a) ^ (vh(b) << 1) ^ (vh(p) << 2), 35) % 4);
    if (k == 0) *closest = *a;
    else if (k == 1) *closest = *b;
    else if (k == 2) { closest->x = (a->x + b->x) * 0.5f; closest->y = (a->y + b->y) * 0.5f; closest->z = (a->z + b->z) * 0.5f; }
    else *closest = *p;
    return 0.0f;
}
void vector3::normalize() { PURE(59); }

#ifndef RUST_SOUND_LIB_CHECK
// The public names the left-in-C++ sounds_parse_table calls (not tested here; the check build's glue defines them).
void snd_init_sounds() { sound_lib_cpp_snd_init_sounds(); }
void sounds_parse_entry(TextFile *tf, int index) { sound_lib_cpp_sounds_parse_entry(tf, index); }
#endif

// ---- The state --------------------------------------------------------------------------------------------------------

struct world_t {
    snd_sound s[SND_MAX_SOUNDS];
    vector3 lp, lv;
    matrix lo;
    float gv[4];
    int backend;
    bool disabled, initialized;
    int muted;
    long saved;
    IKsPropertySet *ps;
    bool eax;
    unsigned char out[64];
    unsigned freq;
    int fa, fb_, fc;
    char sbuf[0x140];
    uint64_t file;
};
static snd_sound out_rec;
static unsigned out_freq;
static int out_a, out_b, out_c;
static uint64_t file_hash;
static void world_get(world_t *w)
{
    memset(w, 0, sizeof *w);
    memcpy(w->s, sounds, sizeof sounds);
    w->lp = snd_listener_pos; w->lv = snd_listener_vel; w->lo = snd_listener_orient;
    memcpy(w->gv, snd_group_volumes, sizeof w->gv);
    w->backend = snd_backend; w->disabled = snd_disabled; w->initialized = snd_sounds_initialized;
    w->muted = eax_reverb_muted; w->saved = eax_saved_reverb; w->ps = eax_property_set; w->eax = eax_enabled;
    memcpy(w->out, &out_rec, sizeof out_rec);
    w->freq = out_freq; w->fa = out_a; w->fb_ = out_b; w->fc = out_c;
    memcpy(w->sbuf, string_buffer, sizeof w->sbuf);
    w->file = file_hash;
}
static void world_set(const world_t *w)
{
    memcpy(sounds, w->s, sizeof sounds);
    snd_listener_pos = w->lp; snd_listener_vel = w->lv; snd_listener_orient = w->lo;
    memcpy(snd_group_volumes, w->gv, sizeof w->gv);
    snd_backend = w->backend; snd_disabled = w->disabled; snd_sounds_initialized = w->initialized;
    eax_reverb_muted = w->muted; eax_saved_reverb = w->saved; eax_property_set = w->ps; eax_enabled = w->eax;
    memcpy(&out_rec, w->out, sizeof out_rec);
    out_freq = w->freq; out_a = w->fa; out_b = w->fb_; out_c = w->fc;
    memcpy(string_buffer, w->sbuf, sizeof w->sbuf);
    file_hash = w->file;
}

static uint64_t rng;
static uint64_t rnd() { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; return rng; }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }
static float rndf()
{
    int k = rndi(28);
    if (k < (int)(sizeof fpool / sizeof fpool[0]))
        return fpool[k];
    return (float)((int64_t)(rnd() % 200001) - 100000) / 1000.0f;
}
static const char *const pool_names[] = { "a.wav", "A.WAV", "ambient\\wind.wav", "b.wav", "voice\\x.wav", "c.wav",
    "interface_confirm.wav", "x", "averyveryveryverylongsoundfilename_0123456789.wav", "d.wav",
    "ambient\\abcdefghijklmnopqrstuvwxyz0.wav", "ambient\\abcdefghijklmnopqrstuvwxyz01.wav" };   // 39 and 40 characters
static void rnd_vec(vector3 *v)
{
    if (rndi(5) == 0) { *v = snd_listener_pos; return; }
    v->x = rndf(); v->y = rndf(); v->z = rndf();
}
static void rnd_record(snd_sound *s)
{
    memset(s, 0, sizeof *s);
    if (rndi(3))
        strcpy(s->name, pool_names[rndi(8)]);
    s->volume = rndi(3) ? fpool[rndi(8)] : rndf();
    s->min_range = rndi(3) ? fpool[rndi(8)] : rndf();
    s->max_range = rndf();
    s->rolloff = rndi(3) ? fpool[rndi(8)] : rndf();
    s->handle = rndi(4) ? rndi(20) - 3 : -1;
    s->group = rndi(4);
    s->loaded = rndi(2);
    s->level_refs = rndi(8) - 4;
    s->load_failed = rndi(5) == 0;
}
static snd_sound base[SND_MAX_SOUNDS];
static void random_world()
{
    memcpy(sounds, base, sizeof sounds);
    for (int i = 0; i < 24; i++)
        rnd_record(&sounds[rndi(4) ? rndi(20) : rndi(SND_MAX_SOUNDS)]);
    rnd_vec(&snd_listener_pos);
    rnd_vec(&snd_listener_vel);
    rnd_vec(&snd_listener_orient.rvec); rnd_vec(&snd_listener_orient.uvec); rnd_vec(&snd_listener_orient.fvec);
    for (int i = 0; i < 4; i++)
        snd_group_volumes[i] = rndi(3) ? fpool[rndi(8)] : rndf();
    snd_backend = rndi(8) ? 1 : 0;
    snd_disabled = rndi(6) == 0;
    snd_sounds_initialized = rndi(2);
    eax_reverb_muted = rndi(3) - (rndi(4) == 0);
    eax_saved_reverb = (long)(rnd() % 20001) - 10000;
    eax_property_set = rndi(5) ? (IKsPropertySet *)&the_ps : NULL;
    eax_enabled = rndi(2);
    ds_eax_property_set = rndi(10) < 7 ? (IKsPropertySet *)&the_ps : NULL;
    if (eax_enabled)
        eax_property_set = &the_ps;   // the game sets both together (eax_init): a NULL set with EAX on crashes either side
    memset(&out_rec, 0xcd, sizeof out_rec);
    out_freq = 0x5eed; out_a = 1; out_b = 2; out_c = 3;
    memset(string_buffer, 0, 0x140);
    file_hash = 0;
}

#define SL_ENTRY(id, name) name,
static const char *const fn_names[SL_COUNT] = { SOUND_LIB_FUNCTIONS(SL_ENTRY) };
#undef SL_ENTRY

static char dir[260];
static uint64_t file_contents(const char *path)
{
    FILE *f = fopen(path, "rb");
    if (!f)
        return 0x404;
    unsigned char b[4096];
    size_t n = fread(b, 1, sizeof b, f);
    fclose(f);
    return bh(b, n) ^ n;
}

struct args_t {
    int h, sig, i2, group;
    float f1, f2, f3;
    bool b1, b2, b3;
    vector3 v1, v2, v3;
    matrix m;
    char name[0x120];
    TextFile *tf;
};
static int rnd_handle(bool checked)
{
    int k = rndi(10);
    if (checked && k == 0) return rndi(3) == 0 ? SND_MAX_SOUNDS : -2 - rndi(3);
    if (k == 1) return -1;
    if (k < 8) return rndi(20);
    return rndi(SND_MAX_SOUNDS);
}

// One side of a call: returns the function's result as bits (0 for void).
static long long run(int f, bool rust, args_t *a)
{
#define R(rsx, cppx) (rust ? (long long)(rsx) : (long long)(cppx))
#define RF(rsx, cppx) (rust ? (long long)fb(rsx) : (long long)fb(cppx))
#define V(rsx, cppx) do { if (rust) rsx; else cppx; } while (0)
    char path[300];
    switch (f) {
    case SL_SND_INIT:
        return R(rs_sound_lib_snd_init((HWND)0x1234, 44100, 16, 2, a->b1, a->b2, a->b3, a->h & 1),
                 sound_lib_cpp_snd_init((HWND)0x1234, 44100, 16, 2, a->b1, a->b2, a->b3, a->h & 1));
    case SL_SND_INIT_SOUNDS: V(rs_sound_lib_snd_init_sounds(), sound_lib_cpp_snd_init_sounds()); return 0;
    case SL_SND_INIT_GROUP_VOLUMES: V(rs_sound_lib_snd_init_group_volumes(), sound_lib_cpp_snd_init_group_volumes()); return 0;
    case SL_SND_CLOSE: V(rs_sound_lib_snd_close(), sound_lib_cpp_snd_close()); return 0;
    case SL_SND_CHANGE_LISTENER:
        V(rs_sound_lib_snd_change_listener(&a->v1, &a->v2, &a->m), sound_lib_cpp_snd_change_listener(&a->v1, &a->v2, &a->m));
        return 0;
    case SL_SND_DO_FRAME: V(rs_sound_lib_snd_do_frame(), sound_lib_cpp_snd_do_frame()); return 0;
    case SL_SND_PAUSE_ALL: V(rs_sound_lib_snd_pause_all(a->sig, a->i2), sound_lib_cpp_snd_pause_all(a->sig, a->i2)); return 0;
    case SL_SND_UNPAUSE_ALL: V(rs_sound_lib_snd_unpause_all(), sound_lib_cpp_snd_unpause_all()); return 0;
    case SL_SND_GET_HANDLE:
        return R(rs_sound_lib_snd_get_handle(a->name, a->f1, a->f2, a->f3, a->group, a->b1),
                 sound_lib_cpp_snd_get_handle(a->name, a->f1, a->f2, a->f3, a->group, a->b1));
    case SL_SND_UNLOAD: V(rs_sound_lib_snd_unload(a->h), sound_lib_cpp_snd_unload(a->h)); return 0;
    case SL_SND_FREE: V(rs_sound_lib_snd_free(a->h), sound_lib_cpp_snd_free(a->h)); return 0;
    case SL_SND_LEVEL_PAGE_IN: V(rs_sound_lib_snd_level_page_in(), sound_lib_cpp_snd_level_page_in()); return 0;
    case SL_SND_LEVEL_RELEASE: V(rs_sound_lib_snd_level_release(), sound_lib_cpp_snd_level_release()); return 0;
    case SL_SND_PLAY:
        return R(rs_sound_lib_snd_play(a->h, a->f1, a->f2, a->sig, a->i2), sound_lib_cpp_snd_play(a->h, a->f1, a->f2, a->sig, a->i2));
    case SL_SND_GET_VOLUME: return RF(rs_sound_lib_snd_get_volume(a->h, a->f1), sound_lib_cpp_snd_get_volume(a->h, a->f1));
    case SL_SND_PLAY_LOOPING:
        return R(rs_sound_lib_snd_play_looping(a->h, a->f1, a->f2, a->sig, a->i2),
                 sound_lib_cpp_snd_play_looping(a->h, a->f1, a->f2, a->sig, a->i2));
    case SL_SND_PLAY_STREAMED:
        return R(rs_sound_lib_snd_play_streamed(a->h, a->f1, a->f2), sound_lib_cpp_snd_play_streamed(a->h, a->f1, a->f2));
    case SL_SND_PLAY_STREAMED_LOOPING:
        return R(rs_sound_lib_snd_play_streamed_looping(a->h, a->f1, a->f2),
                 sound_lib_cpp_snd_play_streamed_looping(a->h, a->f1, a->f2));
    case SL_SND_CALC_VOLUME_3D:
        return RF(rs_sound_lib_snd_calc_volume_3d(a->h, &a->v1, a->f1), sound_lib_cpp_snd_calc_volume_3d(a->h, &a->v1, a->f1));
    case SL_SOUND_EMITTER_CALC_VOLUME:
        return RF(rs_sound_lib_sound_emitter_calc_volume(a->h, &a->v1, &a->v2, a->f1),
                  sound_lib_cpp_sound_emitter_calc_volume(a->h, &a->v1, &a->v2, a->f1));
    case SL_SND_CALC_PAN: return RF(rs_sound_lib_snd_calc_pan(&a->v1), sound_lib_cpp_snd_calc_pan(&a->v1));
    case SL_SOUND_EMITTER_CALC_PAN:
        return RF(rs_sound_lib_sound_emitter_calc_pan(&a->v1, &a->v2), sound_lib_cpp_sound_emitter_calc_pan(&a->v1, &a->v2));
    case SL_SOUND_EMITTER_CALC_DOPPLER:
        return R(rs_sound_lib_sound_emitter_calc_doppler(a->sig, &a->v1, &a->v2),
                 sound_lib_cpp_sound_emitter_calc_doppler(a->sig, &a->v1, &a->v2));
    case SL_SOUND_EMITTER_CALC_DOPPLER_SEGMENT:
        return R(rs_sound_lib_sound_emitter_calc_doppler_segment(a->sig, &a->v1, &a->v2, &a->v3),
                 sound_lib_cpp_sound_emitter_calc_doppler_segment(a->sig, &a->v1, &a->v2, &a->v3));
    case SL_SND_PLAY_3D:
        return R(rs_sound_lib_snd_play_3d(a->h, &a->v1, a->b1, a->sig, a->i2), sound_lib_cpp_snd_play_3d(a->h, &a->v1, a->b1, a->sig, a->i2));
    case SL_SND_STOP: V(rs_sound_lib_snd_stop(a->sig), sound_lib_cpp_snd_stop(a->sig)); return 0;
    case SL_SND_STOP_ALL: V(rs_sound_lib_snd_stop_all(), sound_lib_cpp_snd_stop_all()); return 0;
    case SL_SND_STOP_FADE: V(rs_sound_lib_snd_stop_fade(a->sig, a->i2), sound_lib_cpp_snd_stop_fade(a->sig, a->i2)); return 0;
    case SL_SND_IS_PLAYING: return R(rs_sound_lib_snd_is_playing(a->sig), sound_lib_cpp_snd_is_playing(a->sig));
    case SL_SND_SET_VOLUME: V(rs_sound_lib_snd_set_volume(a->sig, a->f1), sound_lib_cpp_snd_set_volume(a->sig, a->f1)); return 0;
    case SL_SND_SET_PAN: V(rs_sound_lib_snd_set_pan(a->sig, a->f1), sound_lib_cpp_snd_set_pan(a->sig, a->f1)); return 0;
    case SL_SND_SET_FREQUENCY: V(rs_sound_lib_snd_set_frequency(a->sig, a->i2), sound_lib_cpp_snd_set_frequency(a->sig, a->i2)); return 0;
    case SL_SND_GET_FREQUENCY:
        return R(rs_sound_lib_snd_get_frequency(a->sig, &out_freq), sound_lib_cpp_snd_get_frequency(a->sig, &out_freq));
    case SL_SND_GET_FORMAT:
        V(rs_sound_lib_snd_get_format(a->h, &out_a, &out_b, &out_c), sound_lib_cpp_snd_get_format(a->h, &out_a, &out_b, &out_c));
        return 0;
    case SL_SND_SET_GROUP_VOLUME:
        V(rs_sound_lib_snd_set_group_volume(a->group, a->f1), sound_lib_cpp_snd_set_group_volume(a->group, a->f1));
        return 0;
    case SL_SND_GET_SOUND:
        return R((intptr_t)rs_sound_lib_snd_get_sound(a->h), (intptr_t)sound_lib_cpp_snd_get_sound(a->h));
    case SL_SND_GET_SOUND_INFO:
        return R(rs_sound_lib_snd_get_sound_info(a->h, &out_rec), sound_lib_cpp_snd_get_sound_info(a->h, &out_rec));
    case SL_SOUNDS_PARSE_ENTRY:
        a->tf->line = a->sig & 7;   // the parser's position, the same for both sides
        V(rs_sound_lib_sounds_parse_entry(a->tf, a->h), sound_lib_cpp_sounds_parse_entry(a->tf, a->h));
        return 0;
    case SL_SND_IS_DS3D_ENABLED: return R(rs_sound_lib_snd_is_ds3d_enabled(), sound_lib_cpp_snd_is_ds3d_enabled());
    case SL_SND_IS_EAX_ENABLED: return R(rs_sound_lib_snd_is_eax_enabled(), sound_lib_cpp_snd_is_eax_enabled());
    case SL_SND_CALC_ROLLOFF:
        return RF(rs_sound_lib_snd_calc_rolloff(a->f1, a->f2, a->f3), sound_lib_cpp_snd_calc_rolloff(a->f1, a->f2, a->f3));
    case SL_SND_SET_EAX_ENVIRONMENT:
        V(rs_sound_lib_snd_set_eax_environment(a->name), sound_lib_cpp_snd_set_eax_environment(a->name));
        return 0;
    case SL_EAX_SET_ENVIRONMENT: return R(rs_sound_lib_eax_set_environment(a->sig), sound_lib_cpp_eax_set_environment(a->sig));
    case SL_EAX_SET_ENVIRONMENT_BY_NAME:
        return R(rs_sound_lib_eax_set_environment_by_name(a->name), sound_lib_cpp_eax_set_environment_by_name(a->name));
    case SL_EAX_CLOSE: V(rs_sound_lib_eax_close(), sound_lib_cpp_eax_close()); return 0;
    case SL_EAX_INIT: return R(rs_sound_lib_eax_init(), sound_lib_cpp_eax_init());
    case SL_EAX_BUFFER_INIT:
        V(rs_sound_lib_eax_buffer_init(&the_buffer), sound_lib_cpp_eax_buffer_init(&the_buffer));
        return 0;
    case SL_EAX_MUTE_REVERB: V(rs_sound_lib_eax_mute_reverb(), sound_lib_cpp_eax_mute_reverb()); return 0;
    case SL_EAX_RESTORE_REVERB: V(rs_sound_lib_eax_restore_reverb(), sound_lib_cpp_eax_restore_reverb()); return 0;
    case SL_EAX_SAVE_PROPS: {
        // Each side writes its own file; the contents are compared.
        snprintf(path, sizeof path, "%s\\eax_%s.txt", dir, rust ? "rs" : "cpp");
        remove(path);
        eax_property_set = &the_ps;
        long long v = R(rs_sound_lib_eax_save_props(a->b1 ? path : "Z:\\no\\such\\dir\\x.eax"),
                        sound_lib_cpp_eax_save_props(a->b1 ? path : "Z:\\no\\such\\dir\\x.eax"));
        file_hash = file_contents(path);
        return v;
    }
    case SL_EAX_GET_LISTENER_PROPS: {
        EAXLISTENERPROPERTIES p;
        memset(&p, 0x5a, sizeof p);
        eax_property_set = &the_ps;
        V(rs_sound_lib_eax_get_listener_props(&p), sound_lib_cpp_eax_get_listener_props(&p));
        memcpy(&out_rec, &p, sizeof p);
        return 0;
    }
    case SL_EAX_LOAD_PROPS: {
        snprintf(path, sizeof path, "%s\\eax_load_%d.txt", dir, a->sig & 3);
        return R(rs_sound_lib_eax_load_props(a->b1 ? path : "Z:\\no\\such\\dir\\x.eax"),
                 sound_lib_cpp_eax_load_props(a->b1 ? path : "Z:\\no\\such\\dir\\x.eax"));
    }
    case SL_EAX_SET_LISTENER_PROPS: {
        EAXLISTENERPROPERTIES p;
        memset(&p, a->sig & 0xff, sizeof p);
        V(rs_sound_lib_eax_set_listener_props(&p), sound_lib_cpp_eax_set_listener_props(&p));
        return 0;
    }
    }
    return 0;
#undef R
#undef RF
#undef V
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    snprintf(dir, sizeof dir, "%s", argc > 3 ? argv[3] : ".");
    // Four EAX property files: full, short, empty, odd values.
    static const char *const eax_files[4] = {
        "-1000\n-100\n0.5\n1.49\n0.83\n-2602\n0.007\n200\n0.011\n8\n7.5\n1.0\n-5.0\n63\n",
        "-1000\n-100\n0.5\n",
        "",
        "12\nx\n3.25\n-1e3\n7\n0\n0\n0\n0\n25\n1\n1\n1\n-1\n",
    };
    for (int i = 0; i < 4; i++) {
        char p[300];
        snprintf(p, sizeof p, "%s\\eax_load_%d.txt", dir, i);
        FILE *f = fopen(p, "wt");
        if (f) { fputs(eax_files[i], f); fclose(f); }
    }
    rng = seed * 0x2545f4914f6cdd1dull + 1;
    for (int i = 0; i < SND_MAX_SOUNDS; i++)
        if (rndi(2))
            rnd_record(&base[i]);
        else {
            memset(&base[i], 0, sizeof base[i]);
            base[i].handle = -1;
        }
    static TextFile tf;   // the stand-in parser keeps no state in it

    static log_t log_c, log_r;
    long calls[SL_COUNT] = { 0 }, diffs[SL_COUNT] = { 0 };
    long total = 0;
    for (long c = 0; c < cases; c++) {
        int f = 1 + (int)(c % (SL_COUNT - 1));   // every function but snd_params_equal (0)
        random_world();
        args_t a;
        memset(&a, 0, sizeof a);
        bool checked = f == SL_SND_FREE || f == SL_SND_PLAY || f == SL_SND_PLAY_LOOPING || f == SL_SND_PLAY_STREAMED ||
                       f == SL_SND_PLAY_STREAMED_LOOPING || f == SL_SND_GET_FORMAT || f == SL_SND_GET_SOUND ||
                       f == SL_SND_GET_SOUND_INFO;
        a.h = rnd_handle(checked);
        if (!checked && f != SL_SND_UNLOAD && a.h < 0)
            a.h = rndi(20);   // the unchecked indexes stay in the array
        if (f == SL_SND_PLAY_3D && a.h < -1)
            a.h = -1;
        a.sig = rndi(6) ? rndi(40) - 2 : (int)rnd();
        a.i2 = rndi(4) ? rndi(200000) - 50000 : (int)rnd();
        a.group = rndi(4);
        a.f1 = rndf(); a.f2 = rndf(); a.f3 = rndf();
        a.b1 = rndi(2); a.b2 = rndi(2); a.b3 = rndi(3) == 0;
        rnd_vec(&a.v1); rnd_vec(&a.v2); rnd_vec(&a.v3);
        rnd_vec(&a.m.rvec); rnd_vec(&a.m.uvec); rnd_vec(&a.m.fvec);
        static const char *const env_names[] = { "cave", "CAVE", "hangar", "psychotic", "generic", "nosuch", "" };
        if (f == SL_EAX_SET_ENVIRONMENT_BY_NAME || f == SL_SND_SET_EAX_ENVIRONMENT)
            strcpy(a.name, env_names[rndi(7)]);
        else if (rndi(10) == 0)
            strcpy(a.name, pool_names[8]);
        else
            strcpy(a.name, pool_names[rndi(12)]);
        if (f == SL_SND_GET_HANDLE && rndi(3) == 0) {
            // A name, and often the parameters, of a record in use: the search's match path.
            int k = rndi(20);
            if (sounds[k].name[0]) {
                strcpy(a.name, sounds[k].name);
                if (rndi(2)) { a.f1 = sounds[k].min_range; a.f2 = sounds[k].volume; a.f3 = sounds[k].rolloff; }
            }
        }
        if (f == SL_SOUNDS_PARSE_ENTRY)
            a.h = rndi(20);
        if (f == SL_EAX_SET_ENVIRONMENT)
            a.sig = rndi(30) - 2;
        a.tf = &tf;
        world_t w0, wc, wr;
        world_get(&w0);
        case_seed = rnd();

        cur_log = &log_c; log_c.n = 0; call_no = 0;
        long long vc = run(f, false, &a);
        world_get(&wc);

        world_set(&w0);
        cur_log = &log_r; log_r.n = 0; call_no = 0;
        long long vr = run(f, true, &a);
        world_get(&wr);
        cur_log = NULL;

        calls[f]++;
        bool same_world = !memcmp(&wc, &wr, sizeof wc);
        bool same = vc == vr && log_c.n == log_r.n && !memcmp(log_c.v, log_r.v, sizeof(uint64_t) * log_c.n) && same_world;
        if (!same) {
            if (diffs[f] < 3) {
                int at = -1;
                for (int i = 0; i < log_c.n && i < log_r.n; i++)
                    if (log_c.v[i] != log_r.v[i]) { at = i; break; }
                const char *what = "?";
                if (!same_world) {
                    const unsigned char *x = (const unsigned char *)&wc, *y = (const unsigned char *)&wr;
                    size_t o = 0;
                    while (o < sizeof wc && x[o] == y[o]) o++;
                    static char buf[64];
                    snprintf(buf, sizeof buf, "differs at +0x%zx", o);
                    what = buf;
                } else
                    what = "same";
                printf("  differs: %s case %ld (h %d sig %d): result %llx / %llx, log %d / %d (first at %d), world %s\n",
                       fn_names[f], c, a.h, a.sig, (unsigned long long)vc, (unsigned long long)vr, log_c.n, log_r.n, at, what);
            }
            diffs[f]++;
            total++;
        }
        world_set(&w0);
    }
    printf("sound_lib difftest: %ld cases, seed %llu\n", cases, (unsigned long long)seed);
    for (int f = 1; f < SL_COUNT; f++)
        printf("  %-36s %8ld calls %8ld differences\n", fn_names[f], calls[f], diffs[f]);
#ifdef RUST_SOUND_LIB_CHECK
    printf("sound_lib difftest check mode: %ld glue differs lines\n", glue_differs);
    total += glue_differs;
#endif
    printf("sound_lib difftest total: %ld differences\n", total);
    fflush(stdout);
    _exit(total ? 1 : 0);   // no atexit handlers: the snd_init cases registered snd_close many times
}
