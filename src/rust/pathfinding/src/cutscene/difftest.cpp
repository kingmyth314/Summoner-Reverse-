// The differential test of the Rust port's cutscene module (2026-12-15, round 4: src/rust/notes/cutscene.md;
// tools/rust-cutscene-difftest.mjs builds and runs it). Not original code, no game files.
//
// All 19 ported functions run on random fake worlds: up to eight cutscene.tbl entries (names, levels, flags,
// effects with and without an actor, shot effects with shots, lengths and "camera" names, a soundtrack,
// minitracks, fog keys, $VisSet sets, fades), the cutscene object (the playing entry or none, the data path id,
// shot times, the current shot, the fade event, the handles, the soundtrack, the visibility index, the clock),
// six fake characters linked into living_list in random order (names, flags, object flags, type, scripted-actor
// index, prop tags, stand and ready animations, species through a fake char_info, run speed, mount links), five
// effect objects on fx_active_list with owners, cur_summon, cur_character, the saved actors, game_flags, the level's
// file name, the three boss records' stage fields and the serpent's handle, Snow_enabled, the fog multiplier and the
// unit's globals; for cutscene_parse_visset a token stream behind a fake TextFile. Each case calls one function on the
// C++ reference body (cpp_<name>, the unit compiled with RUST_CUTSCENE) and, from the same start, on the Rust export
// (rs_cutscene_<name>). The unit's public names (which the C++ bodies call) are bound to the C++ bodies, so the C++
// side is the C++ alone. Compared: the return value, the out floats, every byte of the cutscene object, the entries,
// the records and strings, the alloc pool, the characters, effect objects and sentinels, the saved actors, the
// unit's globals and the other globals it writes, and the ordered log of the calls into other C++ (the mocks below:
// each logs its arguments and answers from a per-case stream that both sides replay identically). Exit code 0 when
// nothing differs.
//
// What a fake world never holds: an entry whose first fog key comes after the current shot (fogs[-1], a crash in
// both: the Rust counts it), more than 175 characters, a name of 241 characters or more.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stdarg.h>
#include <ctype.h>
#include "engine/rust/cutscene_rust.h"
#include "vsdk/os/console.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/norlsallocpool.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/parse/parse.h"
#include "vsdk/vfile/file.h"
#include "vsdk/gr/gr.h"
#include "vsdk/snd/snd.h"
#include "vsdk/geom/effect_mem.h"
#include "summoner/summoner.h"
#include "summoner/player/player.h"
#include "summoner/interface/interface.h"
#include "engine/camera/camera.h"
#include "engine/ai/boss_ai.h"
#include "engine/gamesound/gamesound.h"
#include "engine/rendering/levelrender.h"
#include "levelscripts/level_scripts.h"
#include "experimental/experimental.h"

// ---- a small generator (xorshift): the world, and the mocks' answers (reset per side) ----
static uint64_t rng_state;
static uint32_t rnd() { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; return (uint32_t)rng_state; }
static int rnd_in(int n) { return (int)(rnd() % (unsigned)n); }
static float rnd_f(float lo, float hi) { return lo + (hi - lo) * (float)(rnd() & 0xffffff) / 16777216.0f; }
static uint64_t ans_state;
static uint32_t ans() { ans_state ^= ans_state << 13; ans_state ^= ans_state >> 7; ans_state ^= ans_state << 17; return (uint32_t)ans_state; }
static float ans_f() { return (float)(int)(ans() % 20001 - 10000) / 64.0f; }

// ---- the call log ----
static char call_log[1 << 16];
static size_t log_len;
static void logf(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int n = vsnprintf(call_log + log_len, sizeof call_log - log_len, fmt, ap);
    va_end(ap);
    if (n > 0 && log_len + n < sizeof call_log)
        log_len += n;
}
static unsigned fbits(float f) { unsigned u; memcpy(&u, &f, 4); return u; }
static const char *s_or(const char *s) { return s ? s : "(null)"; }

// ---- the fake world ----
enum { NCH = 6, NFX = 5, NENT = 8, NINFO = 4 };
struct alignas(16) char_slot { unsigned char bytes[sizeof(Character)]; };
static char_slot chars[NCH];
struct alignas(16) fx_slot { unsigned char bytes[sizeof(effect_object)]; };
static fx_slot fxs[NFX];
struct alignas(16) info_slot { unsigned char bytes[sizeof(char_info)]; };
static info_slot infos[NINFO];
static Character *ch(int i) { return (Character *)chars[i].bytes; }
static effect_object *fx(int i) { return (effect_object *)fxs[i].bytes; }
static char_info *info(int i) { return (char_info *)infos[i].bytes; }
static int char_index(const void *p)
{
    for (int i = 0; i < NCH; i++)
        if (p == ch(i))
            return i;
    if (p == (void *)&living_list)
        return 90;
    return p ? -2 : -1;
}
static int obj_index(const void *p)
{
    int i = char_index(p);
    if (i >= 0)
        return i;
    for (int k = 0; k < NFX; k++)
        if (p == fx(k))
            return 50 + k;
    return p ? -2 : -1;
}
static int char_handle(int i) { return 200 + 7 * i; }
static char *char_names[NCH];
alignas(16) static char arena[1 << 16];
static size_t arena_used;
static char *astr(const char *s)
{
    size_t n = strlen(s) + 1;
    char *p = arena + arena_used;
    memcpy(p, s, n);
    arena_used = (arena_used + n + 7) & ~(size_t)7;
    return p;
}
static void *aalloc(size_t n)
{
    void *p = arena + arena_used;
    memset(p, 0, n);
    arena_used = (arena_used + n + 15) & ~(size_t)15;
    return p;
}
alignas(16) static char pool[1 << 14];
static size_t pool_used;
static const char *const cs_names[] = { "intro", "Tiger-Escape", "Serpent-Escape", "PHNX-Escape", "Nar-LeneleAct4",
                                        "serpent-dismount", "Placeholder", "Ghost-Escape", "INTRO", "nar-leneleact4" };
static const char *const levels[] = { "forest", "any", "Placeholder", "temple", "ANY" };
static const char *const actor_names[] = { "Joseph", "Tiger", "Serpent", "guard", "Flece", "Phoenix", "nobody" };
static const char *const fx_names[] = { "fx_glow", "fx_camera_flash", "CAMERA_shake", "fx_smoke" };

// The TextFile of cutscene_parse_visset: a token list and a cursor.
static TextFile *const fake_tf = (TextFile *)(void *)&fxs[0];   // an address only; the mocks never read it
static char tokens[40][24];
static int ntok, tok_pos;

static cutscene_cs_cpp *cpp_cs() { return static_cast<cutscene_cs_cpp *>(&the_cutscene); }

static void random_entry(cutscene_entry *e, int idx)
{
    memset(e, 0, sizeof *e);
    e->name = astr(cs_names[rnd_in(10)]);
    e->level = astr(levels[rnd_in(5)]);
    e->script = rnd_in(2) ? e->level : astr("script_x");
    e->flags = (ushort)rnd_in(4);
    e->num_cameras = (short)rnd_in(5);
    for (int i = 0; i < e->num_cameras; i++)
        e->cameras[i] = astr(rnd_in(2) ? "cam_a.csc" : "cam_b.csc");
    e->num_effects = (short)rnd_in(3);
    for (int i = 0; i < e->num_effects; i++) {
        cutscene_effect *f = (cutscene_effect *)aalloc(sizeof *f);
        f->name = astr(fx_names[rnd_in(4)]);
        f->character = rnd_in(3) ? astr(actor_names[rnd_in(7)]) : NULL;
        e->effects[i] = f;
    }
    e->num_shot_effects = (short)rnd_in(MAX_CUTSCENE_SHOT_EFFECTS + 1);
    int shot = rnd_in(2) - 1;
    for (int i = 0; i < e->num_shot_effects; i++) {
        cutscene_shot_effect *f = (cutscene_shot_effect *)aalloc(sizeof *f);
        f->name = astr(fx_names[rnd_in(4)]);
        shot += rnd_in(3) ? rnd_in(2) : -1;
        f->shot = (short)shot;
        f->character = rnd_in(3) ? NULL : astr(actor_names[rnd_in(7)]);
        f->length = (short)(rnd_in(4) - 1);
        e->shot_effects[i] = f;
    }
    e->soundtrack = rnd_in(2) ? astr("track.wav") : NULL;
    e->num_minitracks = (short)rnd_in(MAX_CUTSCENE_MINITRACKS + 1);
    shot = rnd_in(2) - 1;
    for (int i = 0; i < e->num_minitracks; i++) {
        cutscene_minitrack *m = (cutscene_minitrack *)aalloc(sizeof *m);
        m->name = astr("mini.wav");
        shot += rnd_in(3) ? rnd_in(2) : -1;
        m->shot = (short)shot;
        e->minitracks[i] = m;
    }
    e->num_fogs = (short)(1 + rnd_in(4));
    shot = -1 - rnd_in(2);
    for (int i = 0; i < e->num_fogs; i++) {
        cutscene_fog *f = (cutscene_fog *)aalloc(sizeof *f);
        f->near_dist = rnd_f(0, 500);
        f->far_dist = rnd_f(500, 5000);
        shot += rnd_in(3);
        f->shot = (short)shot;
        e->fogs[i] = f;
    }
    e->num_vissets = (short)rnd_in(5);
    shot = rnd_in(2) - 1;
    for (int i = 0; i < e->num_vissets; i++) {
        cutscene_visset *v = (cutscene_visset *)aalloc(sizeof *v);
        shot += 1 + rnd_in(2);
        v->shot = (ushort)shot;
        v->count = (ushort)rnd_in(5);
        for (int k = 0; k < v->count; k++)
            v->names[k] = astr(rnd_in(2) ? "$vis_a" : "$vis_b");
        e->vissets[i] = v;
    }
    e->num_fades = (short)rnd_in(5);
    shot = rnd_in(2) - 1;
    for (int i = 0; i < e->num_fades; i++) {
        cutscene_fade *f = (cutscene_fade *)aalloc(sizeof *f);
        f->fade_out = rnd_in(5) ? rnd_in(2) : 2;
        f->time = rnd_f(-1, 3);
        f->length = rnd_in(8) ? rnd_f(0, 4) : (rnd_in(2) ? 3e9f : -0.0f);
        shot += rnd_in(2);
        f->shot = (short)shot;
        e->fades[i] = f;
    }
    (void)idx;
}

static int name_hash(const char *s)
{
    uint32_t h = 2166136261u;
    for (; *s; s++)
        h = (h ^ (uint32_t)tolower((unsigned char)*s)) * 16777619u;
    return (int)h;
}

static void random_world()
{
    arena_used = 0;
    pool_used = 0;
    memset(pool, 0, sizeof pool);
    memset(&the_cutscene, 0, sizeof the_cutscene);
    memset(cutscene_entries, 0, sizeof(cutscene_entry) * NENT);
    cutscene_num_entries = rnd_in(NENT + 1);
    for (int i = 0; i < NENT; i++)
        random_entry(&cutscene_entries[i], i);
    // the level
    memset(&level_info, 0, sizeof level_info);
    strcpy(level_info.filename, rnd_in(2) ? "forest" : "TEMPLE");
    // characters
    memset(chars, 0, sizeof chars);
    for (int i = 0; i < NINFO; i++) {
        memset(info(i), 0, sizeof(char_info));
        static const int sp[NINFO] = { 0, SPECIES_TIGER_RIDER, SPECIES_PHOENIX_RIDER, 3 };
        info(i)->species = sp[i];
    }
    int order[NCH];
    for (int i = 0; i < NCH; i++)
        order[i] = i;
    for (int i = NCH - 1; i > 0; i--) {
        int j = rnd_in(i + 1), t = order[i];
        order[i] = order[j];
        order[j] = t;
    }
    int nlive = rnd_in(NCH + 1);
    memset(&living_list, 0, sizeof(Character));
    Character *prev = &living_list;
    for (int k = 0; k < NCH; k++) {
        Character *c = ch(order[k]);
        int i = order[k];
        char_names[i] = astr(actor_names[rnd_in(7)]);
        c->handle = char_handle(i);
        c->type = rnd_in(3) ? 7 : 1;
        c->obj_flags = rnd() & 0x7;
        static const unsigned bits[] = { 0x1, 0x2, 0x10, 0x20, 0x400, 0x800, 0x2000000, 0x8, 0x40000 };
        c->flags = 0;
        for (unsigned b : bits)
            if (rnd_in(2))
                c->flags |= b;
        c->cutscene_object = rnd_in(3) - 1;
        c->prop_tag = rnd_in(5);
        c->default_prop_tag = rnd_in(5);
        c->anim_stand = rnd_in(3);
        c->anim_ready = rnd_in(3);
        c->info = info(rnd_in(NINFO));
        c->run_speed = rnd_f(0, 10);
        c->mount_link = rnd_in(NCH + 2) - 1;
        c->mount_flags = rnd() & 3;
        c->ai.target = rnd_in(4);
        if (k < nlive) {
            prev->live_next = c;
            c->live_prev = prev;
            prev = c;
        }
    }
    prev->live_next = &living_list;
    living_list.live_prev = prev;
    // effect objects
    memset(fxs, 0, sizeof fxs);
    memset(&fx_active_list, 0, sizeof(effect_object));
    int nfx = rnd_in(NFX + 1);
    effect_object *fp = &fx_active_list;
    for (int i = 0; i < nfx; i++) {
        effect_object *o = fx(i);
        o->handle = 1000 + i;
        o->obj_flags = rnd() & 3;
        o->owner = rnd_in(3) ? char_handle(rnd_in(NCH)) : -1;
        fp->fx_next = o;
        fp = o;
    }
    fp->fx_next = &fx_active_list;
    for (int i = nfx; i < NFX; i++) {
        fx(i)->handle = 1000 + i;
        fx(i)->obj_flags = rnd() & 3;
    }
    cur_summon = rnd_in(3) ? NULL : ch(rnd_in(NCH));
    cur_character = ch(rnd_in(NCH));
    // the object
    cutscene &c = the_cutscene;
    c.data = rnd_in(10) ? &cutscene_entries[rnd_in(NENT)] : NULL;
    c.path_id = rnd_in(5) - 1;
    c.time_offset = rnd_in(3) ? 0.0f : rnd_f(-1, 2);
    c.end_time = rnd_f(0, 20);
    c.start_time = rnd_in(4) ? rnd() : 0xffffff00u + (rnd() & 0xff);
    c.num_sequences = (short)(rnd_in(6) - (rnd_in(8) == 0));
    float t = 0;
    for (int i = 0; i < MAX_CUTSCENE_SEQUENCES; i++) {
        c.sequences[i].start = t;
        t += rnd_in(6) ? rnd_f(0, 5) : 0;
        c.sequences[i].end = t;
    }
    c.cur_sequence = (short)(rnd_in(c.num_sequences + 3) - 1);
    c.cur_fade_event = (short)rnd_in(4);
    c.sequence_started = rnd_in(2);
    for (int i = 0; i < MAX_CUTSCENE_EFFECTS; i++)
        c.effect_handles[i] = rnd_in(3) ? -1 : rnd_in(60);
    for (int i = 0; i < MAX_CUTSCENE_SHOT_EFFECTS; i++)
        c.fx_handles[i] = rnd_in(3) ? -1 : rnd_in(60);
    c.soundtrack_sound = rnd_in(5) - 1;
    for (int i = 0; i < MAX_CUTSCENE_MINITRACKS; i++)
        c.minitrack_sounds[i] = rnd_in(4) - 1;
    c.vis_index = rnd_in(5) - 1;
    // the playing entry's first fog key is never after the current shot (fogs[-1]: a crash in both)
    if (c.data && c.data->fogs[0]->shot > c.cur_sequence)
        c.data->fogs[0]->shot = c.cur_sequence;
    // the saved actors
    memset(cutscene_saved_actors, 0, sizeof cutscene_saved_actors);
    cutscene_num_saved_actors = rnd_in(NCH + 1);
    for (int i = 0; i < cutscene_num_saved_actors; i++) {
        cutscene_saved_actors[i].name_hash = rnd_in(4) ? name_hash(actor_names[rnd_in(7)]) : (int)rnd();
        unsigned w = rnd();
        memcpy((char *)&cutscene_saved_actors[i] + 4, &w, 4);
    }
    // the unit's globals and the others it reads or writes
    cutscene_saved_fog_multiplier = rnd_f(0, 2);
    cutscene_saved_fog_near = rnd_f(0, 100);
    cutscene_saved_fog_far = rnd_f(100, 1000);
    cutscene_last_time = rnd_in(3) ? rnd_f(0, 20) : 0;
    cutscene_playing = rnd_in(2);
    cutscene_pending_name = rnd_in(4) ? (rnd_in(2) ? cutscene_entries[rnd_in(NENT)].name : astr(cs_names[rnd_in(10)])) : NULL;
    cutscene_saved_music = rnd_in(4) - 1;
    cutscene_stream_sound = rnd_in(4) - 1;
    static const int gf[] = { 0x1, 0x4, 0x8, 0x10, 0x20, 0x8000, 0x200 };
    game_flags = 0;
    for (int b : gf)
        if (rnd_in(2))
            game_flags |= b;
    if (rnd_in(2))
        game_flags |= 0x20;
    cutscene_active_count = rnd_in(3);
    cutscene_frametime = rnd_f(0, 1);
    frame_show_loading_icon = rnd_in(2);
    Gr_level_fog_multiplier = rnd_f(0, 2);
    Snow_enabled = rnd_in(2);
    tiger.target_stage = rnd_in(4);
    serpent.target_stage = rnd_in(4);
    phoenix.target_stage = rnd_in(4);
    serpent_handle = rnd_in(4) ? char_handle(rnd_in(NCH)) : 999;
    // the TextFile tokens ($VisSet lines)
    ntok = 0;
    tok_pos = 0;
    int lines = rnd_in(3);
    for (int l = 0; l < lines || ntok == 0; l++) {
        strcpy(tokens[ntok++], rnd_in(6) ? "$VisSet:" : "$Fade In:");
        snprintf(tokens[ntok++], 24, "%d", rnd_in(8) - 1);
        int nn = rnd_in(6) ? rnd_in(5) : 15 + rnd_in(4);
        for (int k = 0; k < nn && ntok < 38; k++)
            strcpy(tokens[ntok++], rnd_in(8) ? (rnd_in(2) ? "\"$vis_x\"" : "\"$VIS_y\"") : "\"bad\"");
        if (ntok >= 36)
            break;
    }
}

// ---- the mocks: every game function the unit (and the glue's shims) call; each logs and answers ----
extern "C" int difftest_printf(const char *fmt, ...)
{
    char b[256];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(b, sizeof b, fmt, ap);
    va_end(ap);
    logf("printf(%s) ", b);
    return 0;
}
char *Character::get_name()
{
    int i = char_index(this);
    return i >= 0 && i < NCH ? char_names[i] : (char *)"sentinel";
}
int fx_attach_to_character(const char *effect, int handle, int tag, int source, bool a, bool b)
{
    logf("attach(%s,%d,%d,%d,%d,%d) ", effect, handle, tag, source, a, b);
    return ans() % 4 == 0 ? -1 : 100 + (int)(ans() % 50);
}
int fx_add_effect(const char *effect, const vector3 *pos, const matrix *orient, bool flag)
{
    logf("add(%s,%d,%d,%d) ", effect, pos == &vector3_zero, orient == &identity_matrix, flag);
    return ans() % 4 == 0 ? -1 : 100 + (int)(ans() % 50);
}
vfx_base *vfx_preload(const char *name, int *out_index)
{
    logf("preload(%s,%p) ", name, (void *)out_index);
    return NULL;
}
void snd_level_page_in() { logf("page_in "); }
int snd_get_handle(const char *name, float min_range, float volume, float rolloff, int group, bool from_start)
{
    logf("snd_get(%s,%x,%x,%x,%d,%d) ", name, fbits(min_range), fbits(volume), fbits(rolloff), group, from_start);
    return ans() % 3 == 0 ? -1 : (int)(ans() % 10);
}
void fx_destroy(int handle) { logf("fx_destroy(%d) ", handle); }
void snd_stop(int sig) { logf("snd_stop(%d) ", sig); }
void snd_free(int handle) { logf("snd_free(%d) ", handle); }
int file_add_path(const char *dir, const char *exts)
{
    logf("add_path(%s,%s) ", dir, exts);
    return ans() % 4 == 0 ? -1 : (int)(ans() % 5);
}
void file_remove_path(int path_id) { logf("remove_path(%d) ", path_id); }
void cutscene_draw_loading() { logf("draw_loading "); }
void cutscene_loading_finish() { logf("loading_finish "); }
void cutscene_begin_loading(int total) { logf("begin_loading(%d) ", total); }
void level_vis_force_reset() { logf("vis_reset "); }
void level_vis_force_add(const char *name) { logf("vis_add(%s) ", name); }
void level_vis_force_begin() { logf("vis_begin "); }
void level_vis_force_end() { logf("vis_end "); }
// File (cutscene::load_files, which stays C++, through the Rust's shim and the C++ load_data)
static int file_reads;
int File::open(const char *name, int mode, int path_id)
{
    logf("open(%s,%d,%d) ", name, mode, path_id);
    file_reads = 0;
    return ans() % 6 == 0 ? -1 : 0;
}
int File::read_int(int min_ver, int def)
{
    int k = file_reads++;
    int v = k == 0 ? (ans() % 10 ? 0x52435343 : 7) : k == 1 ? (ans() % 10 ? 0x20000 : 0x1ffff) : (int)(ans() % 4);
    logf("read_int(%d)=%d ", k, v);
    return v;
}
float File::read_float(int min_ver, float def) { logf("read_float "); return ans_f(); }
void File::set_version(int ver) { logf("set_version(%x) ", ver); }
int File::close() { logf("close "); return 0; }
void cutscene_camera_tracks_clear() { logf("tracks_clear "); }
void cutscene_camera_sequence::read_track(File *f, float s)
{
    int i = (int)(this - the_cutscene.sequences);
    start = s;
    end = s + (float)(ans() % 100) / 16.0f;
    logf("read_track(%d,%x) ", i, fbits(s));
}
// TextFile (cutscene_parse_visset)
bool TextFile::Accept(const char *str)
{
    bool ok = this == fake_tf && tok_pos < ntok && strcmp(tokens[tok_pos], str) == 0;
    logf("accept(%s)=%d ", str, ok);
    if (ok)
        tok_pos++;
    return ok;
}
bool TextFile::Peek(const char *str)
{
    bool ok = tok_pos < ntok && strncmp(tokens[tok_pos], str, strlen(str)) == 0;
    logf("peek(%s)=%d ", str, ok);
    return ok;
}
int TextFile::ParseInt()
{
    int v = tok_pos < ntok ? atoi(tokens[tok_pos]) : 0;
    if (tok_pos < ntok)
        tok_pos++;
    logf("parse_int=%d ", v);
    return v;
}
int TextFile::ParseString(char *dest, int size, char open_quote, char close_quote)
{
    const char *t = tok_pos < ntok ? tokens[tok_pos] : "";
    if (tok_pos < ntok)
        tok_pos++;
    size_t n = strlen(t);
    if (n >= 2 && t[0] == '"')
        memcpy(dest, t + 1, n - 2), dest[n - 2] = 0;
    else
        strcpy(dest, t);
    logf("parse_string(%d,%c%c)=%s ", size, open_quote, close_quote, dest);
    return (int)strlen(dest);
}
void *NoRlsAllocPool::Alloc(int size)
{
    logf("alloc(%d,%d) ", this == &cutscene_alloc_pool, size);
    if (size < 0x40 && ans() % 16 == 0)
        return NULL;
    if (pool_used + size + 16 > sizeof pool)
        return NULL;
    void *p = pool + pool_used;
    pool_used = (pool_used + size + 7) & ~(size_t)7;
    return p;
}
void summon_stash_for_cutscene() { logf("stash "); }
void fx_destroy_spell_effects() { logf("destroy_spell_fx "); }
void fx_pause_for_cutscene() { logf("fx_pause "); }
void ui_input_lock() { logf("lock "); }
void ui_input_unlock() { logf("unlock "); }
float fog_get_far_current() { logf("fog_far "); return ans_f(); }
float fog_get_near_current() { logf("fog_near "); return ans_f(); }
void level_ambient_pause_all() { logf("amb_pause "); }
void level_ambient_unpause_all() { logf("amb_unpause "); }
int music_get_current() { logf("music_cur "); return (int)(ans() % 4) - 1; }
void music_stop(int fade_ms) { logf("music_stop(%d) ", fade_ms); }
void music_play(int index, bool loop) { logf("music_play(%d,%d) ", index, loop); }
void snd_stop_all() { logf("stop_all "); }
void camera::set_sequence_transform(vector3 *origin, matrix3 *orient)
{
    logf("set_transform(%d,%p,%p) ", this == &game_camera, (void *)origin, (void *)orient);
}
void camera::end_sequence(bool restore) { logf("end_sequence(%d,%d) ", this == &game_camera, restore); }
void camera::start_sequence(cutscene_camera_sequence *seq)
{
    logf("start_sequence(%d,%d) ", this == &game_camera, (int)(seq - the_cutscene.sequences));
}
bool cutscene_script_load(const char *name) { logf("script_load(%s) ", name); return ans() & 1; }
void cutscene_script_unload() { logf("script_unload "); }
void cutscene_script_entries_frame() { logf("script_frame "); }
void ai_state::goals_mark_keep() { logf("keep(%d) ", char_index((char *)this - offsetof(Character, ai))); }
bool ai_state::is_mode(int mode, int sub)
{
    logf("is_mode(%d,%d,%d) ", char_index((char *)this - offsetof(Character, ai)), mode, sub);
    return ans() % 3 == 0;
}
void ai_state::go_idle() { logf("idle(%d) ", char_index((char *)this - offsetof(Character, ai))); }
void Character::clear_all_effects() { logf("clear_fx(%d) ", char_index(this)); }
void Character::set_speed_scale(float speed, bool now) { logf("speed(%d,%x,%d) ", char_index(this), fbits(speed), now); }
void Character::set_ai_active(int on) { logf("ai_active(%d,%d) ", char_index(this), on); }
void Character::set_armour_alt_texture(bool on, bool force) { logf("alt_tex(%d,%d,%d) ", char_index(this), on, force); }
void Character::refresh_item_status_effects() { logf("refresh(%d) ", char_index(this)); }
Character *Character::get_mount()
{
    int i = char_index(this);
    int m = i >= 0 && i < NCH ? mount_link : -1;
    logf("get_mount(%d)=%d ", i, m);
    return m >= 0 && m < NCH ? ch(m) : NULL;
}
Character *living_from_handle(int handle)
{
    logf("lfh(%d) ", handle);
    for (int i = 0; i < NCH; i++)
        if (ch(i)->handle == handle)
            return ch(i);
    return NULL;
}
int name_hash_nocase(const char *name) { logf("hash(%s) ", name); return name_hash(name); }
void hover_tint_set_object(obj *o, float r, float g, float b) { logf("tint_obj(%p,%x,%x,%x) ", (void *)o, fbits(r), fbits(g), fbits(b)); }
void hover_tint_set_character(lobj *l, float r, float g, float b) { logf("tint_char(%p,%x,%x,%x) ", (void *)l, fbits(r), fbits(g), fbits(b)); }
void gr_set_vsync(bool on) { logf("vsync(%d) ", on); }
void serpent_set_cutscene_walk_anim() { logf("serpent_walk "); }
void snd_level_release() { logf("level_release "); }
void snd_stop_fade(int sig, int ms) { logf("stop_fade(%d,%d) ", sig, ms); }
void fog_set_distances(float near_dist, float far_dist) { logf("fog_set(%x,%x) ", fbits(near_dist), fbits(far_dist)); }
void effects_release_cutscene_memory() { logf("release_mem "); }
void frametime_restore_limits() { logf("restore_limits "); }
void fx_resume_after_cutscene() { logf("fx_resume "); }
void summon_restore_after_cutscene() { logf("summon_restore "); }
void gr_fade_in(int ms) { logf("fade_in(%d) ", ms); }
void gr_fade_out(int ms) { logf("fade_out(%d) ", ms); }
void levelrender_fade_reset() { logf("lr_fade_reset "); }
void combat_mode_set(bool on) { logf("combat(%d) ", on); }
bool game_is_paused() { logf("paused "); return ans() % 6 == 0; }
unsigned int exp_repro_time_ms()
{
    unsigned v = ans() % 4 ? the_cutscene.start_time + ans() % 20000 : ans();
    logf("time=%u ", v);
    return v;
}
void gameseq_set_state(int state) { logf("gameseq(%d) ", state); }
int snd_play_streamed(int handle, float volume, float pan)
{
    logf("streamed(%d,%x,%x) ", handle, fbits(volume), fbits(pan));
    return (int)(ans() % 5);
}
int fx_create_world(const char *effect, bool flag) { logf("world(%s,%d) ", effect, flag); return ans() % 4 == 0 ? -1 : 300 + (int)(ans() % 9); }
int fx_create_at_camera(const char *effect, bool flag) { logf("at_cam(%s,%d) ", effect, flag); return ans() % 4 == 0 ? -1 : 400 + (int)(ans() % 9); }
char *stristr(const char *str, const char *sub)
{
    size_t n = strlen(sub);
    for (const char *p = str; *p; p++)
        if (_strnicmp(p, sub, n) == 0)
            return (char *)p;
    return NULL;
}
obj *obj_from_handle_b(int handle)
{
    logf("ofh(%d) ", handle);
    if (handle < 0 || handle % 3 == 0)
        return NULL;
    return fx(handle % NFX);
}
int snd_play(int handle, float volume, float pan, int a, int unused)
{
    logf("snd_play(%d,%x,%x,%d,%d) ", handle, fbits(volume), fbits(pan), a, unused);
    return 0;
}
void game_change_level(const char *filename, void *arg) { logf("change_level(%s,%s) ", filename, s_or((const char *)arg)); }

// ---- the unit's public names: the C++ bodies (so the C++ side is the C++ alone) ----
bool cutscene::bind_actors(cutscene_entry *e) { return static_cast<cutscene_cs_cpp *>(this)->cpp_bind_actors(e); }
bool cutscene::load_sounds(cutscene_entry *e) { return static_cast<cutscene_cs_cpp *>(this)->cpp_load_sounds(e); }
void cutscene::unload() { static_cast<cutscene_cs_cpp *>(this)->cpp_unload(); }
int cutscene::set_data_path(const char *name) { return static_cast<cutscene_cs_cpp *>(this)->cpp_set_data_path(name); }
void cutscene::clear_data_path() { static_cast<cutscene_cs_cpp *>(this)->cpp_clear_data_path(); }
bool cutscene::load_data(cutscene_entry *e) { return static_cast<cutscene_cs_cpp *>(this)->cpp_load_data(e); }
void cutscene::get_fog_distances(float *n, float *f) { static_cast<cutscene_cs_cpp *>(this)->cpp_get_fog_distances(n, f); }
void cutscene::apply_vis_overrides() { static_cast<cutscene_cs_cpp *>(this)->cpp_apply_vis_overrides(); }
int cutscene_parse_visset(cutscene_entry *e, TextFile *tf) { return cpp_cutscene_parse_visset(e, tf); }
void cutscene_play(const char *name) { cpp_cutscene_play(name); }
void cutscene_start_special_cases(const char *name) { cpp_cutscene_start_special_cases(name); }
void cutscene_cleanup() { cpp_cutscene_cleanup(); }
void cutscene_end_special_cases(const char *name) { cpp_cutscene_end_special_cases(name); }
void cutscene_sequence_update() { cpp_cutscene_sequence_update(); }
void cutscene_events_frame() { cpp_cutscene_events_frame(); }
void cutscene_shutdown_stub() { cpp_cutscene_shutdown_stub(); }
void cutscene_play_escape() { cpp_cutscene_play_escape(); }
void cutscene_change_level_for(const char *name) { cpp_cutscene_change_level_for(name); }
void cmd_stop_cutscene() { cpp_cmd_stop_cutscene(); }

// ---- one case ----
enum {
    F_BIND_ACTORS, F_LOAD_SOUNDS, F_UNLOAD, F_SET_DATA_PATH, F_CLEAR_DATA_PATH, F_LOAD_DATA, F_GET_FOG_DISTANCES,
    F_APPLY_VIS_OVERRIDES, F_PARSE_VISSET, F_PLAY, F_START_SPECIAL_CASES, F_CLEANUP, F_END_SPECIAL_CASES,
    F_SEQUENCE_UPDATE, F_EVENTS_FRAME, F_SHUTDOWN_STUB, F_PLAY_ESCAPE, F_CHANGE_LEVEL_FOR, F_CMD_STOP_CUTSCENE, F_COUNT
};
static const char *const fn_names[F_COUNT] = {
    "cutscene::bind_actors", "cutscene::load_sounds", "cutscene::unload", "cutscene::set_data_path",
    "cutscene::clear_data_path", "cutscene::load_data", "cutscene::get_fog_distances", "cutscene::apply_vis_overrides",
    "cutscene_parse_visset", "cutscene_play", "cutscene_start_special_cases", "cutscene_cleanup",
    "cutscene_end_special_cases", "cutscene_sequence_update", "cutscene_events_frame", "cutscene_shutdown_stub",
    "cutscene_play_escape", "cutscene_change_level_for", "cmd_stop_cutscene",
};
struct args {
    cutscene_entry *e;
    const char *name;
};
struct result {
    long long r;
    float n, f;
};
static result run(int f, const args &x, bool rust)
{
    result o;
    memset(&o, 0, sizeof o);
    o.n = 12345.0f;
    o.f = -12345.0f;
    cutscene *c = &the_cutscene;
    switch (f) {
    case F_BIND_ACTORS: o.r = rust ? rs_cutscene_bind_actors(c, x.e) : cpp_cs()->cpp_bind_actors(x.e); break;
    case F_LOAD_SOUNDS: o.r = rust ? rs_cutscene_load_sounds(c, x.e) : cpp_cs()->cpp_load_sounds(x.e); break;
    case F_UNLOAD: rust ? rs_cutscene_unload(c) : cpp_cs()->cpp_unload(); break;
    case F_SET_DATA_PATH: o.r = rust ? rs_cutscene_set_data_path(c, x.name) : cpp_cs()->cpp_set_data_path(x.name); break;
    case F_CLEAR_DATA_PATH: rust ? rs_cutscene_clear_data_path(c) : cpp_cs()->cpp_clear_data_path(); break;
    case F_LOAD_DATA: o.r = rust ? rs_cutscene_load_data(c, x.e) : cpp_cs()->cpp_load_data(x.e); break;
    case F_GET_FOG_DISTANCES:
        if (rust)
            rs_cutscene_get_fog_distances(c, &o.n, &o.f);
        else
            cpp_cs()->cpp_get_fog_distances(&o.n, &o.f);
        break;
    case F_APPLY_VIS_OVERRIDES: rust ? rs_cutscene_apply_vis_overrides(c) : cpp_cs()->cpp_apply_vis_overrides(); break;
    case F_PARSE_VISSET: o.r = rust ? rs_cutscene_parse_visset(x.e, fake_tf) : cpp_cutscene_parse_visset(x.e, fake_tf); break;
    case F_PLAY: rust ? rs_cutscene_play(x.name) : cpp_cutscene_play(x.name); break;
    case F_START_SPECIAL_CASES: rust ? rs_cutscene_start_special_cases(x.name) : cpp_cutscene_start_special_cases(x.name); break;
    case F_CLEANUP: rust ? rs_cutscene_cleanup() : cpp_cutscene_cleanup(); break;
    case F_END_SPECIAL_CASES: rust ? rs_cutscene_end_special_cases(x.name) : cpp_cutscene_end_special_cases(x.name); break;
    case F_SEQUENCE_UPDATE: rust ? rs_cutscene_sequence_update() : cpp_cutscene_sequence_update(); break;
    case F_EVENTS_FRAME: rust ? rs_cutscene_events_frame() : cpp_cutscene_events_frame(); break;
    case F_SHUTDOWN_STUB: rust ? rs_cutscene_shutdown_stub() : cpp_cutscene_shutdown_stub(); break;
    case F_PLAY_ESCAPE: rust ? rs_cutscene_play_escape() : cpp_cutscene_play_escape(); break;
    case F_CHANGE_LEVEL_FOR: rust ? rs_cutscene_change_level_for(x.name) : cpp_cutscene_change_level_for(x.name); break;
    case F_CMD_STOP_CUTSCENE: rust ? rs_cutscene_cmd_stop_cutscene() : cpp_cmd_stop_cutscene(); break;
    }
    return o;
}

// ---- the state both sides are compared on ----
struct region {
    const char *name;
    void *p;
    size_t n;
};
static region regions[64];
static int nregions;
static void add_region(const char *name, void *p, size_t n) { regions[nregions++] = { name, p, n }; }
#define REG(v) add_region(#v, (void *)&(v), sizeof(v))
static size_t state_size()
{
    size_t t = 0;
    for (int i = 0; i < nregions; i++)
        t += regions[i].n;
    return t;
}
static void capture(unsigned char *buf)
{
    for (int i = 0; i < nregions; i++) {
        memcpy(buf, regions[i].p, regions[i].n);
        buf += regions[i].n;
    }
}
static void restore(const unsigned char *buf)
{
    for (int i = 0; i < nregions; i++) {
        memcpy(regions[i].p, buf, regions[i].n);
        buf += regions[i].n;
    }
}
// The first difference, named.
static bool compare(const unsigned char *a, const unsigned char *b, char *why, size_t cap)
{
    size_t off = 0;
    for (int i = 0; i < nregions; i++) {
        size_t n = regions[i].n;
        if (memcmp(a + off, b + off, n)) {
            size_t k = 0;
            while (a[off + k] == b[off + k])
                k++;
            snprintf(why, cap, "%s +0x%zx: cpp %02x rust %02x", regions[i].name, k, a[off + k], b[off + k]);
            return true;
        }
        off += n;
    }
    return false;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    unsigned seed = argc > 2 ? (unsigned)atoi(argv[2]) : 1;
    rng_state = 0x9e3779b97f4a7c15ull ^ ((uint64_t)seed << 20) ^ seed;
    const bool trace = getenv("CS_DIFFTEST_TRACE") != NULL;

    REG(the_cutscene);
    add_region("cutscene_entries", cutscene_entries, sizeof(cutscene_entry) * NENT);
    REG(arena);
    REG(pool);
    REG(pool_used);
    REG(chars);
    add_region("living_list", &living_list, sizeof(Character));
    REG(fxs);
    add_region("fx_active_list", &fx_active_list, sizeof(effect_object));
    REG(cutscene_saved_actors);
    REG(cutscene_num_saved_actors);
    REG(cutscene_saved_fog_multiplier);
    REG(cutscene_saved_fog_near);
    REG(cutscene_saved_fog_far);
    REG(cutscene_last_time);
    REG(cutscene_num_entries);
    REG(cutscene_playing);
    REG(cutscene_pending_name);
    REG(cutscene_saved_music);
    REG(cutscene_stream_sound);
    REG(game_flags);
    REG(cutscene_active_count);
    REG(cutscene_frametime);
    REG(frame_show_loading_icon);
    REG(Gr_level_fog_multiplier);
    REG(Snow_enabled);
    REG(tiger.target_stage);
    REG(serpent.target_stage);
    REG(phoenix.target_stage);
    REG(serpent_handle);
    REG(cur_summon);
    REG(cur_character);
    REG(tok_pos);
    const size_t sz = state_size();
    unsigned char *start = (unsigned char *)malloc(sz), *after_cpp = (unsigned char *)malloc(sz),
                  *after_rs = (unsigned char *)malloc(sz);
    static char log_cpp[sizeof call_log];

    long runs[F_COUNT] = { 0 }, diffs[F_COUNT] = { 0 }, total = 0;
    for (long n = 0; n < cases; n++) {
        int f = rnd_in(F_COUNT);
        random_world();
        // the two members events_frame calls only while an entry plays dereference data unchecked
        if ((f == F_GET_FOG_DISTANCES || f == F_APPLY_VIS_OVERRIDES) && !the_cutscene.data) {
            the_cutscene.data = &cutscene_entries[0];
            if (the_cutscene.data->fogs[0]->shot > the_cutscene.cur_sequence)
                the_cutscene.data->fogs[0]->shot = the_cutscene.cur_sequence;
        }
        args x;
        x.e = &cutscene_entries[rnd_in(NENT)];
        if (f == F_LOAD_DATA && rnd_in(8) == 0)
            x.e = NULL;
        if (f == F_PARSE_VISSET) {
            x.e->num_vissets = (short)(rnd_in(4) ? rnd_in(4) : 15 + rnd_in(2));
            for (int i = 0; i < x.e->num_vissets; i++)
                if (!x.e->vissets[i]) {
                    x.e->vissets[i] = (cutscene_visset *)aalloc(sizeof(cutscene_visset));
                    x.e->vissets[i]->shot = (ushort)i;
                }
        }
        int k = rnd_in(4);
        x.name = k == 0 ? cs_names[rnd_in(10)] : k == 1 ? cutscene_entries[rnd_in(NENT)].name : k == 2 ? "unknown"
                                                                                              : cs_names[rnd_in(3) + 3];
        if (f == F_SET_DATA_PATH && rnd_in(6) == 0)
            x.name = rnd_in(2) ? NULL : "Ghost-Escape_cscript.tbl";
        uint64_t answers = ((uint64_t)rnd() << 32 | rnd()) | 1;
        if (trace)
            fprintf(stderr, "case %ld %s\n", n, fn_names[f]);

        capture(start);
        ans_state = answers;
        log_len = 0;
        call_log[0] = 0;
        result rc = run(f, x, false);
        capture(after_cpp);
        memcpy(log_cpp, call_log, log_len + 1);
        size_t len_cpp = log_len;

        restore(start);
        ans_state = answers;
        log_len = 0;
        call_log[0] = 0;
        result rr = run(f, x, true);
        capture(after_rs);

        runs[f]++;
        total++;
        char why[300] = "";
        bool d = false;
        if (rc.r != rr.r) {
            snprintf(why, sizeof why, "result cpp %lld rust %lld", rc.r, rr.r);
            d = true;
        } else if (fbits(rc.n) != fbits(rr.n) || fbits(rc.f) != fbits(rr.f)) {
            snprintf(why, sizeof why, "out floats cpp %08x %08x rust %08x %08x", fbits(rc.n), fbits(rc.f), fbits(rr.n), fbits(rr.f));
            d = true;
        } else if (len_cpp != log_len || memcmp(log_cpp, call_log, log_len)) {
            size_t i = 0;
            while (i < len_cpp && i < log_len && log_cpp[i] == call_log[i])
                i++;
            size_t from = i > 60 ? i - 60 : 0;
            snprintf(why, sizeof why, "call log at %zu: cpp \"%.120s\" rust \"%.120s\"", i, log_cpp + from, call_log + from);
            d = true;
        } else {
            d = compare(after_cpp, after_rs, why, sizeof why);
        }
        if (d) {
            if (diffs[f] < 3)
                printf("difference in %s (case %ld): %s\n", fn_names[f], n, why);
            diffs[f]++;
        }
    }
    long all = 0;
    printf("cutscene difftest: %ld cases, per function:\n", total);
    for (int f = 0; f < F_COUNT; f++) {
        printf("  %-32s %8ld calls %6ld differences\n", fn_names[f], runs[f], diffs[f]);
        all += diffs[f];
    }
    printf("cutscene difftest: %ld cases, %ld differences\n", total, all);
    return all ? 1 : 0;
}
