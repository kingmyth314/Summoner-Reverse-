// The differential test of the Rust port's game_sound module (round 9, 2026-12-17; src/rust/notes/game_sound.md),
// driven by tools/rust-game_sound-difftest.mjs. Not original code.
//
// Links the two C++ units (game/gamesound.cpp, vsdk/unnamed_sound_emitter_0x546150.cpp) and vsdk/timestamp.cpp with
// the glue (modern/rust_game_sound.cpp) built with RUST_GAME_SOUND_CHECK, so every call below goes through the real
// check: the C++ first, its sound calls made (here: into the fake library below) and recorded, then the Rust from the
// same state with the calls replayed, the states, results and call lists compared. A difference is logged by the glue
// ("rust game_sound: <fn> differs (#n of m ..."), and counted here per function.
//
// The fake sound library answers from its own generator (volumes around the 0.1 cut, playing or not, failed plays,
// a "too long" text into string_buffer from snd_get_handle), so both sides see the same answers only through the
// replay. Each case draws a random module state (the 128 emitters and their list, the counters, the tickers, the
// music globals and tracks, the surface and feedback tables, a level's faces) and calls one of the 29 functions.
//
//   difftest.exe CASES SEED
#define REPRO_RAND_STANDIN
#include "modern/repro_rand.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <math.h>
#include "vsdk/os/timestamp.h"
#include "vsdk/os/console.h"
#include "vsdk/math/vector.h"
#include "vsdk/snd/snd.h"
#include "vsdk/snd/ds.h"
#include "engine/gamesound/gamesound.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "modern/sound_trace.h"
#include "engine/rust/game_sound_rust.h"

// ---- What the units and the glue need from the game -------------------------------------------------------------------
char string_buffer[0x200];
int game_flags;
s3d_level level_s3d;
extern int music_play_signature, music_sound_handle, music_index;
extern bool music_looping;

static unsigned long long g_state = 1;
static unsigned g_next()
{
    g_state ^= g_state << 13;
    g_state ^= g_state >> 7;
    g_state ^= g_state << 17;
    return (unsigned)(g_state >> 11);
}
static int g_range(int n) { return (int)(g_next() % (unsigned)n); }
static float g_float()
{
    static const float special[] = { 0.0f, -0.0f, 0.05f, 0.1f, 0.10000001f, 0.09999999f, 0.5f, 1.0f, 2.0f, 999.0f, 1000.0f, 1001.0f, -1.0f };
    if (g_range(4) == 0)
        return special[g_range(sizeof special / sizeof special[0])];
    return (float)(g_next() % 2000000) / 1000000.0f * (g_range(8) ? 1.0f : 10.0f) - (g_range(6) ? 0.0f : 1.0f);
}

// The fake world's own generator: the library's answers.
static unsigned long long w_state = 7;
static unsigned w_next()
{
    w_state ^= w_state << 13;
    w_state ^= w_state >> 7;
    w_state ^= w_state << 17;
    return (unsigned)(w_state >> 11);
}
static float w_volume()
{
    static const float v[] = { 0.0f, 0.1f, 0.10000001f, 0.09f, 0.3f, 0.75f, 1.0f };
    if (w_next() % 3 == 0)
        return v[w_next() % 7];
    return (float)(w_next() % 1000) / 1000.0f;
}

#define NS 24
static snd_sound fake_sounds[NS];

int snd_get_handle(const char *name, float, float, float, int, bool)
{
    if (w_next() % 7 == 0) {
        sprintf(string_buffer, "Sound filename %s too long\n", name ? name : "(null)");
        return -1;
    }
    return (int)(w_next() % NS);
}
int snd_load(int, bool) { return w_next() % 5 == 0 ? -1 : 3; }
static int fake_sig() { return w_next() % 6 == 0 ? -1 : (int)(w_next() % 64); }
int snd_play(int, float, float, int, int) { return fake_sig(); }
int snd_play_looping(int, float, float, int, int) { return fake_sig(); }
int snd_play_streamed(int, float, float) { return fake_sig(); }
int snd_play_streamed_looping(int, float, float) { return fake_sig(); }
int snd_play_3d(int, const vector3 *, bool, int, int) { return fake_sig(); }
void snd_stop(int) {}
void snd_stop_fade(int, int) {}
bool snd_is_playing(int) { return (w_next() & 1) != 0; }
void snd_set_volume(int, float) {}
void snd_set_group_volume(int, float) {}
void snd_set_pan(int, float) {}
void snd_set_frequency(int, int) {}
int snd_get_sound_info(int handle, snd_sound *out)
{
    if (handle < 0 || handle >= NS)
        return -1;
    *out = fake_sounds[handle];
    return 0;
}
snd_sound *snd_get_sound(int handle) { return handle >= 0 && handle < NS ? &fake_sounds[handle] : NULL; }
bool snd_file_exists(const char *) { return w_next() % 4 != 0; }
void snd_get_format(int, int *a, int *b, int *c)
{
    if (a) *a = 11025 * (1 + (int)(w_next() % 4));
    if (b) *b = 16;
    if (c) *c = 1;
}
float snd_calc_volume_3d(int, const vector3 *, float) { return w_volume(); }
float sound_emitter_calc_volume(int, const vector3 *, const vector3 *, float) { return w_volume(); }
float snd_calc_pan(const vector3 *) { return (float)((int)(w_next() % 2001) - 1000) / 1000.0f; }
float sound_emitter_calc_pan(const vector3 *, const vector3 *) { return (float)((int)(w_next() % 2001) - 1000) / 1000.0f; }
int sound_emitter_calc_doppler(int freq, const vector3 *, const vector3 *) { return freq + (int)(w_next() % 401) - 200; }
int sound_emitter_calc_doppler_segment(int freq, const vector3 *, const vector3 *, const vector3 *) { return freq + (int)(w_next() % 401) - 200; }
int ds_get_channel(int) { return (int)(w_next() % 8) - 2; }
int ds3d_update_buffer(int, float, float, const vector3 *, const vector3 *) { return 0; }
int species_is_hero(int species) { return species >= 0 && species <= 3; }
float frand() { return (float)rand() * (1.0f / 32768.0f); }
// vector3's out-of-line members the emitter unit calls (vsdk/unnamed_vector_0x523f30.cpp's bodies).
void vector3::zero() { x = 0.0f; y = 0.0f; z = 0.0f; }
int vector3::is_zero() const { return x == 0.0f && y == 0.0f && z == 0.0f ? 1 : 0; }

// The glue's log: the "differs" lines, counted per function.
static unsigned long long diffs_by_fn[GS_F_COUNT];
static const char *const names[GS_F_COUNT] = {
    "sound_ref_load", "game_play_sound", "sound_play_2d", "sound_play_3d_at", "surface_play_sound",
    "lobj_face_get_surface", "music_play", "music_is_playing", "music_get_current", "music_stop",
    "music_set_volume", "surface_sound_table_reset", "music_find_by_name", "feedback_play",
    "sound_emitter_reset", "sound_emitter_find_free", "sound_emitter_find_quietest", "sound_emitter_stop",
    "sound_emitter_play", "sound_emitter_stub_false", "sound_emitter_update_volume", "sound_emitter_update_pan",
    "sound_emitter_update_frequency", "sound_emitters_init", "sound_create_emitter", "sound_emitter_delete",
    "sound_emitter_update_position", "sound_emitter_pause", "sound_emitter_unpause",
};
// The glue reads its planted-fault key at the first frame: off here.
int exp_ini_int(const char *, const char *, int def) { return def; }
#if __has_include("modern/ds_shims.h")
// helper_sound's recorder: no other module records here.
extern "C" int ds_shim_mode(void) { return 0; }
#endif
static int quiet_log;
void exp_log(const char *fmt, ...)
{
    char buf[2048];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(buf, sizeof buf, fmt, ap);
    va_end(ap);
    const char *d = strstr(buf, " differs (#");
    if (d) {
        const char *p = buf + strlen("rust game_sound: ");
        for (int f = 0; f < GS_F_COUNT; f++)
            if ((size_t)(d - p) == strlen(names[f]) && !strncmp(p, names[f], d - p)) {
                unsigned long long n = strtoull(d + strlen(" differs (#"), NULL, 10);
                if (n > diffs_by_fn[f])
                    diffs_by_fn[f] = n;
            }
    }
    if (!quiet_log)
        printf("%s\n", buf);
}

// The public names of the glue (the five traced ones under their cpp_ names).
int cpp_sound_create_emitter(int sound, int update_ms, int delay_ms);
int cpp_sound_emitter_delete(int emitter, int fade);
void cpp_sound_emitter_update_position(int emitter, const vector3 *pos, const vector3 *vel, float scale);
void cpp_sound_emitter_pause(int emitter);
void cpp_sound_emitter_unpause(int emitter);
void rust_game_sound_frame();

// ---- A random state ----------------------------------------------------------------------------------------------------
static const char *const track_names[] = { "town", "Battle1", "BATTLE2", "dungeon", "credits", "Orenia", "lenele", "x" };
static const char *const ask_names[] = { "town", "TOWN", "battle1", "battle2", "Dungeon", "none", "", "lenele", "LeNeLe", "x" };
static char ref_names[4][16] = { "a.wav", "b.wav", "monster\\c.wav", "d" };
static lobj fake_lobjs[4];
static lobj_face fake_faces[4][8];
static int fake_bms[1 + 16];
static void random_vec(vector3 *v)
{
    v->x = g_float() * 100.0f;
    v->y = g_float() * 10.0f;
    v->z = g_float() * 100.0f;
    if (g_range(8) == 0)
        v->x = v->y = v->z = 0.0f;
}
static void random_state()
{
    for (int h = 0; h < NS; h++) {
        snd_sound *s = &fake_sounds[h];
        memset(s, 0, sizeof *s);
        sprintf(s->name, "sound%02d.wav", h);
        s->volume = g_range(10) ? (float)(1 + g_range(255)) / 255.0f : 0.0f;
        s->min_range = g_float() * 10.0f;
        s->max_range = g_float() * 100.0f;
        s->rolloff = g_float();
        s->handle = g_range(3) ? g_range(40) : -1;
    }
    Timestamp_ticker = 1 + g_range(100000);
    Timestamp_realtime_ticker = 1 + g_range(100000);
    // The emitters: random records, the USED ones on the list in a random order.
    sound_emitters_enabled = g_range(10) != 0;
    int order[SOUND_MAX_EMITTERS], n = 0;
    int density = 1 + g_range(4);
    for (int i = 0; i < SOUND_MAX_EMITTERS; i++) {
        sound_emitter *e = &sound_emitters[i];
        e->flags = g_range(4) < density ? SOUND_EMITTER_USED : 0;
        if (g_range(5) == 0) e->flags |= SOUND_EMITTER_PAUSED;
        if (g_range(4) == 0) e->flags |= SOUND_EMITTER_SEGMENT;
        if (g_range(6) == 0) e->flags |= SOUND_EMITTER_FLAG8;
        e->sound = g_range(8) ? g_range(NS) : -1;
        e->sig = g_range(3) ? g_range(64) : -1;
        e->volume = g_float();
        if (g_range(3) == 0) e->volume = (float)g_range(1000) / 1000.0f;
        e->pan = g_float();
        e->volume_scale = g_range(2) ? 1.0f : -1.0f;
        e->frequency_set = 11025 + g_range(400) - 200;
        e->frequency = 11025 * (1 + g_range(4));
        random_vec(&e->pos);
        random_vec(&e->last_pos);
        if (g_range(4) == 0) e->last_pos = e->pos;
        random_vec(&e->vel);
        e->update_ms = g_range(500);
        e->update_timer.value = g_range(6) ? Timestamp_realtime_ticker + g_range(400) - 300 : -1;
        e->repeat_delay = g_range(3) ? 0 : g_range(5000);
        e->repeat_timer.value = g_range(3) ? Timestamp_ticker + g_range(4000) - 3000 : -1;
        random_vec(&e->seg_a);
        random_vec(&e->seg_b);
        e->next = e->prev = NULL;
        if (e->flags & SOUND_EMITTER_USED)
            order[n++] = i;
    }
    for (int i = n - 1; i > 0; i--) {
        int j = g_range(i + 1), t = order[i];
        order[i] = order[j];
        order[j] = t;
    }
    sound_emitter *prev = &sound_emitter_list_head;
    for (int k = 0; k < n; k++) {
        sound_emitter *e = &sound_emitters[order[k]];
        prev->next = e;
        e->prev = prev;
        prev = e;
    }
    prev->next = &sound_emitter_list_head;
    sound_emitter_list_head.prev = prev;
    // The voice count: at 16 or more the quietest must exist (else the C++ itself reads sound_emitters[-1]).
    int playing = 0, quiet = 0;
    for (int k = 0; k < n; k++) {
        sound_emitter *e = &sound_emitters[order[k]];
        if (e->sig >= 0) {
            playing++;
            if (e->volume < 1000.0f) quiet++;
        }
    }
    sound_emitters_num_playing = g_range(4) ? playing : g_range(20);
    if (sound_emitters_num_playing >= SOUND_MAX_PLAYING && !quiet)
        sound_emitters_num_playing = 15;
    // The music.
    num_music_tracks = g_range(9);
    for (int i = 0; i < 8; i++) {
        music_tracks[i].name = track_names[g_range(8)];
        music_tracks[i].filename = track_names[g_range(8)];
    }
    music_play_signature = g_range(3) ? g_range(64) : -1;
    music_sound_handle = g_range(NS);
    music_index = g_range(3) ? g_range(8) : -1;
    music_looping = g_range(2) != 0;
    // The tables.
    for (int a = 0; a < MAX_SURFACES; a++)
        for (int b = 0; b < MAX_SURFACES; b++)
            surface_sound_table[a][b] = g_range(4) ? -1 : g_range(NS);
    *game_sound_gs_d.surface_default = g_range(5);
    *game_sound_gs_d.num_surface_types = g_range(6);
    for (int i = 0; i < 8; i++) {
        game_sound_gs_d.surface_types[i].bitmap = g_range(12);
        game_sound_gs_d.surface_types[i].surface = g_range(5);
    }
    for (int i = 0; i < 64; i++)
        game_sound_gs_d.feedback_sounds[i] = g_range(6) ? g_range(NS) : 0;
    for (int i = 0; i < MAX_FEEDBACK_PARTY * MAX_FEEDBACK_EVENTS; i++) {
        game_sound_gs_d.feedback_first_sound[i] = (ubyte)g_range(40);
        game_sound_gs_d.feedback_sound_count[i] = (ubyte)(g_range(3) ? g_range(5) : 0);
        game_sound_gs_d.feedback_chance[i] = (ubyte)(g_range(4) ? g_range(101) : 255);
    }
    game_flags = (g_range(4) ? 0x200 : 0) | (g_range(5) ? 0 : 0x20) | (g_range(16) << 12);
    // The level: four objects with eight faces each; texture 0 reads fake_bms[0] (the entry before the table).
    for (int i = 0; i < 4; i++) {
        fake_lobjs[i].faces = fake_faces[i];
        for (int f = 0; f < 8; f++)
            fake_faces[i][f].texture = (ushort)g_range(17);
    }
    for (int i = 0; i < 17; i++)
        fake_bms[i] = g_range(12);
    level_s3d.meshes = fake_lobjs;
    level_s3d.texture_bms = &fake_bms[1];
    memset(string_buffer, 0, sizeof string_buffer);
    if (g_range(2))
        sprintf(string_buffer, "old text %d", g_range(1000));
    srand(g_next());
}

static unsigned long long calls_by_fn[GS_F_COUNT];

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    unsigned long long seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    g_state = seed * 0x9e3779b97f4a7c15ULL + 1;
    w_state = seed * 0x2545f4914f6cdd1dULL + 3;
    quiet_log = !(argc > 3);   // a third argument: print the glue's difference lines
    rust_game_sound_frame();     // the banner, and the report at exit (atexit)
    for (long c = 0; c < cases; c++) {
        random_state();
        int f = g_range(GS_F_COUNT);
        calls_by_fn[f]++;
        int em = g_range(12) ? g_range(SOUND_MAX_EMITTERS) : (g_range(2) ? -1 : SOUND_MAX_EMITTERS);
        int em_in = g_range(SOUND_MAX_EMITTERS);      // the unchecked ones get a valid index
        vector3 pos, vel;
        random_vec(&pos);
        random_vec(&vel);
        sound_ref ref;
        ref.name = g_range(6) ? ref_names[g_range(4)] : NULL;
        ref.handle = g_range(3) ? -1 : g_range(NS);
        ref.params[0] = (ubyte)g_range(256);
        ref.params[1] = (ubyte)g_range(256);
        ref.params[2] = (ubyte)g_range(256);
        ref._pad0b = 0;
        switch (f) {
        case GS_F_SOUND_REF_LOAD: sound_ref_load(&ref, g_range(2) != 0); break;
        case GS_F_GAME_PLAY_SOUND: game_play_sound(g_range(NS) - 2, g_float(), g_float(), g_range(3), g_range(3)); break;
        case GS_F_SOUND_PLAY_2D: sound_play_2d(g_range(NS) - 2, g_float()); break;
        case GS_F_SOUND_PLAY_3D_AT: sound_play_3d_at(g_range(NS) - 2, &pos); break;
        case GS_F_SURFACE_PLAY_SOUND: surface_play_sound(g_range(MAX_SURFACES), g_range(MAX_SURFACES), &pos); break;
        case GS_F_LOBJ_FACE_GET_SURFACE: lobj_face_get_surface(g_range(5) - 1, g_range(9) - 1); break;
        case GS_F_MUSIC_PLAY: music_play(g_range(10) - 1, g_range(2) != 0); break;
        case GS_F_MUSIC_IS_PLAYING: music_is_playing(); break;
        case GS_F_MUSIC_GET_CURRENT: music_get_current(); break;
        case GS_F_MUSIC_STOP: music_stop(g_range(3) * 100); break;
        case GS_F_MUSIC_SET_VOLUME: music_set_volume(g_float()); break;
        case GS_F_SURFACE_SOUND_TABLE_RESET: surface_sound_table_reset(); break;
        case GS_F_MUSIC_FIND_BY_NAME: music_find_by_name(ask_names[g_range(10)]); break;
        case GS_F_FEEDBACK_PLAY: feedback_play(g_range(6), g_range(MAX_FEEDBACK_EVENTS), &pos); break;
        case GS_F_EM_RESET: sound_emitter_reset(em_in); break;
        case GS_F_EM_FIND_FREE:
            if (g_range(4) == 0)
                for (int i = 0; i < SOUND_MAX_EMITTERS - g_range(3); i++) sound_emitters[i].flags |= SOUND_EMITTER_USED;
            sound_emitter_find_free();
            break;
        case GS_F_EM_FIND_QUIETEST: sound_emitter_find_quietest(); break;
        case GS_F_EM_STOP: sound_emitter_stop(em_in, g_range(3) * 100 - 100); break;
        case GS_F_EM_PLAY: sound_emitter_play(em_in); break;
        case GS_F_EM_STUB_FALSE: sound_emitter_stub_false(); break;
        case GS_F_EM_UPDATE_VOLUME: sound_emitter_update_volume(em_in, g_float()); break;
        case GS_F_EM_UPDATE_PAN: sound_emitter_update_pan(em_in); break;
        case GS_F_EM_UPDATE_FREQUENCY: sound_emitter_update_frequency(em_in); break;
        case GS_F_EMITTERS_INIT: sound_emitters_init(); break;
        case GS_F_CREATE_EMITTER:
            if (g_range(6) == 0)
                for (int i = 0; i < SOUND_MAX_EMITTERS; i++) sound_emitters[i].flags |= SOUND_EMITTER_USED;
            cpp_sound_create_emitter(g_range(NS), g_range(500), g_range(3) ? 0 : g_range(5000));
            break;
        case GS_F_EM_DELETE: {
            // A used emitter is on the list; an unused one is not touched.
            cpp_sound_emitter_delete(em_in, g_range(3) * 100);
            break;
        }
        case GS_F_EM_UPDATE_POSITION: cpp_sound_emitter_update_position(em, &pos, g_range(4) ? &vel : NULL, g_float()); break;
        case GS_F_EM_PAUSE: cpp_sound_emitter_pause(em); break;
        case GS_F_EM_UNPAUSE: cpp_sound_emitter_unpause(em); break;
        }
    }
    unsigned long long total = 0;
    printf("per function (top-level calls, differences):\n");
    for (int f = 0; f < GS_F_COUNT; f++) {
        printf("  %-32s %8llu calls %8llu differences\n", names[f], calls_by_fn[f], diffs_by_fn[f]);
        total += diffs_by_fn[f];
    }
    printf("game_sound difftest: %ld cases, seed %llu, %llu differences\n", cases, seed, total);
    quiet_log = 0;
    return total ? 1 : 0;
}
