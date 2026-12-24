// The Rust port, round 14, stage 2 (2026-12-22; src/rust/notes/features_host.md): the glue of the host lane "features", the
// files of src/decomp/experimental/ except controller.cpp (keys) and repro.cpp (traces_b), for tools/link-build.mjs --rust.
// Empty without RUST_HOST_FEATURES. Not original code.
//
// Under RUST_HOST_FEATURES the Rust (src/rust/pathfinding/src/features/) defines the public names of those files (exp_ini_int,
// ui_gr_bitmap, exp_frame_end ...) and their shared data; the C++ definitions are cpp_<name> (experimental.h's EXP_CPP) and stay
// whole as the reference. Each Rust entry point asks ft_host(): 0 ([Debug] RustHost=0) calls the C++ through the table ft_cpp below,
// 1 runs the Rust. Under RUST_HOST_FEATURES_RETIRED (--retire host_features) the C++ bodies are compiled out, the table is all NULL
// and ft_host() is 1.
//
// This file also gives the Rust: exp_log (variadic, which Rust cannot define: it formats here and hands the line to the side that
// writes), the game's values it reads through C++ types (classes, structures whose layout is the C++'s), and the lists of
// exp_frame_end / exp_level_loaded (experimental/exp_module_hooks.h, the same inline functions the C++ hooks call).
#ifdef RUST_HOST_FEATURES
#ifndef RUST_HOST_FEATURES_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/host_features.rs, the alias rows in tools/retire-aliases-screens.mjs)

#include <windows.h>
#include <stdio.h>
#include <stdarg.h>
#include <string.h>
#include <time.h>
#include "modern/modern.h"
#include "experimental/experimental.h"
#include "experimental/exp_module_hooks.h"
#include "../../summonerfix/keynames.h"
#include "vsdk/vsdk.h"
#include "vsdk/vfile/file.h"
#include "vsdk/vfile/packfile/file_packfile.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/snd/snd.h"
#include "engine/camera/camera.h"
#include "summoner/summoner.h"
#include "summoner/level_info.h"
#include "summoner/interface/interface.h"
#include "summoner/interface/new_saveload.h"
#include "summoner/player/player.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"

extern bool play_intro_movies;        // 0x5930bd (gameopts.cpp)
extern bool Print_screen_as_targa;    // 0x5fc022 (gameopts.cpp)
extern int levelrender_attach_count;  // display.cpp's
extern int levelrender_opaque_count;
extern int levelrender_sort_count;
extern int levelrender_list_cap;
extern float interface_view_fov;      // 0x5bd818

#ifndef RUST_HOST_FEATURES_RETIRED
// The C++ reference (EXP_CPP in each file).
int cpp_exp_ini_int(const char *section, const char *key, int def);
int cpp_exp_ini_string(const char *section, const char *key, const char *def, char *out, int n);
int cpp_exp_fix_opt_in(const char *key);
void cpp_exp_vlog(const char *fmt, va_list ap);
void cpp_exp_game_options_init();
void cpp_exp_level_reverb(const char *name);
void cpp_exp_cheats_load_keys();
void cpp_exp_cheats_init();
int cpp_exp_cheat_scale_xp(int xp);
void cpp_exp_cheat_key(int scan);
bool cpp_exp_ws_full_panel();
void cpp_ui_gr_bitmap(int bm, int x, int y, gr::Mode mode);
void cpp_ui_gr_bitmap_ex(int bm, int x, int y, int w, int h, int sx, int sy, gr::Mode mode);
void cpp_ui_gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, gr::Mode mode);
void cpp_ui_gr_bitmap_float(int bm, float x, float y, float scale, float angle, gr::Mode mode);
void cpp_ui_gr_string(int x, int y, const char *s, int font, gr::Mode mode);
void cpp_ui_gr_rect(int x, int y, int w, int h, gr::Mode mode, float z);
void cpp_ui_gr_line(float x1, float y1, float x2, float y2, gr::Mode mode);
namespace gr {
void cpp_ui_set_clip(int x, int y, int w, int h);
}
void cpp_ui_gr_get_clip(int *x, int *y, int *w, int *h);
int cpp_ui_gr_screen_width();
int cpp_ui_gr_screen_height();
int cpp_exp_ws_real_screen_height();
int cpp_ui_mouse_get_pos(int *x, int *y, int *z);
int cpp_exp_ws_mouse_tick(int *x, int *y, int *z);
int cpp_exp_ws_side_panel_begin(bool frame);
void cpp_exp_ws_side_panel_end(int undo);
int cpp_exp_ws_view_width();
int cpp_exp_ws_view_height();
int cpp_exp_ws_panel_width(int width);
void cpp_exp_bm_entries_allocated(int index, int count);
void cpp_exp_bm_loaded(int index, int count, const char *filename, int w, int h, bool reduced);
bool cpp_exp_bm_nominal_size(int index, int *w, int *h);
void cpp_exp_font_hires(struct Font *f);
int cpp_exp_bm_real_point(int bm, int *x, int *y, int nominal_w);
#ifdef EXPERIMENTAL_BUILD
void cpp_exp_autosave_init();
void cpp_exp_autosave_frame();
void cpp_exp_autosave_level_loaded(bool ok);
bool cpp_exp_autosave_enabled();
#endif
void cpp_exp_display_init();
void cpp_exp_display_frame();
void cpp_exp_frame_begin();
void cpp_exp_frame_end();
void cpp_exp_level_loaded(bool ok);
#define FT_CPP(f) cpp_##f
#define FT_CPP_GR(f) gr::cpp_##f
#ifdef EXPERIMENTAL_BUILD
#define FT_CPP_EXP(f) cpp_##f
#else
#define FT_CPP_EXP(f) NULL
#endif
#else
#define FT_CPP(f) NULL
#define FT_CPP_GR(f) NULL
#define FT_CPP_EXP(f) NULL
#endif

// The table of the C++ reference, in the field order of features/sys.rs's FtCpp (count first, checked by the Rust).
struct FtCpp {
    long long count;
    int (*exp_ini_int)(const char *, const char *, int);
    int (*exp_ini_string)(const char *, const char *, const char *, char *, int);
    int (*exp_fix_opt_in)(const char *);
    void (*exp_game_options_init)();
    void (*exp_level_reverb)(const char *);
    void (*exp_cheats_load_keys)();
    void (*exp_cheats_init)();
    int (*exp_cheat_scale_xp)(int);
    void (*exp_cheat_key)(int);
    bool (*exp_ws_full_panel)();
    void (*ui_gr_bitmap)(int, int, int, gr::Mode);
    void (*ui_gr_bitmap_ex)(int, int, int, int, int, int, int, gr::Mode);
    void (*ui_gr_bitmap_stretched)(int, int, int, int, int, int, int, int, int, gr::Mode);
    void (*ui_gr_bitmap_float)(int, float, float, float, float, gr::Mode);
    void (*ui_gr_string)(int, int, const char *, int, gr::Mode);
    void (*ui_gr_rect)(int, int, int, int, gr::Mode, float);
    void (*ui_gr_line)(float, float, float, float, gr::Mode);
    void (*ui_set_clip)(int, int, int, int);
    void (*ui_gr_get_clip)(int *, int *, int *, int *);
    int (*ui_gr_screen_width)();
    int (*ui_gr_screen_height)();
    int (*exp_ws_real_screen_height)();
    int (*ui_mouse_get_pos)(int *, int *, int *);
    int (*exp_ws_mouse_tick)(int *, int *, int *);
    int (*exp_ws_side_panel_begin)(bool);
    void (*exp_ws_side_panel_end)(int);
    int (*exp_ws_view_width)();
    int (*exp_ws_view_height)();
    int (*exp_ws_panel_width)(int);
    void (*exp_bm_entries_allocated)(int, int);
    void (*exp_bm_loaded)(int, int, const char *, int, int, bool);
    bool (*exp_bm_nominal_size)(int, int *, int *);
    void (*exp_font_hires)(struct Font *);
    int (*exp_bm_real_point)(int, int *, int *, int);
    void (*exp_autosave_init)();
    void (*exp_autosave_frame)();
    void (*exp_autosave_level_loaded)(bool);
    bool (*exp_autosave_enabled)();
    void (*exp_display_init)();
    void (*exp_display_frame)();
    void (*exp_frame_begin)();
    void (*exp_frame_end)();
    void (*exp_level_loaded)(bool);
};
static_assert(sizeof(gr::Mode) == 4, "gr::Mode is passed as its 32 bits (features/sys.rs)");

extern "C" {

extern const FtCpp ft_cpp;   // (extern: a const has internal linkage in C++)
const FtCpp ft_cpp = {
    (long long)(sizeof(FtCpp) / sizeof(void *) - 1),
    FT_CPP(exp_ini_int), FT_CPP(exp_ini_string), FT_CPP(exp_fix_opt_in), FT_CPP(exp_game_options_init), FT_CPP(exp_level_reverb),
    FT_CPP(exp_cheats_load_keys), FT_CPP(exp_cheats_init), FT_CPP(exp_cheat_scale_xp), FT_CPP(exp_cheat_key),
    FT_CPP(exp_ws_full_panel), FT_CPP(ui_gr_bitmap), FT_CPP(ui_gr_bitmap_ex), FT_CPP(ui_gr_bitmap_stretched), FT_CPP(ui_gr_bitmap_float),
    FT_CPP(ui_gr_string), FT_CPP(ui_gr_rect), FT_CPP(ui_gr_line), FT_CPP_GR(ui_set_clip), FT_CPP(ui_gr_get_clip),
    FT_CPP(ui_gr_screen_width), FT_CPP(ui_gr_screen_height), FT_CPP(exp_ws_real_screen_height), FT_CPP(ui_mouse_get_pos),
    FT_CPP(exp_ws_mouse_tick), FT_CPP(exp_ws_side_panel_begin), FT_CPP(exp_ws_side_panel_end), FT_CPP(exp_ws_view_width),
    FT_CPP(exp_ws_view_height), FT_CPP(exp_ws_panel_width),
    FT_CPP(exp_bm_entries_allocated), FT_CPP(exp_bm_loaded), FT_CPP(exp_bm_nominal_size), FT_CPP(exp_font_hires), FT_CPP(exp_bm_real_point),
    FT_CPP_EXP(exp_autosave_init), FT_CPP_EXP(exp_autosave_frame), FT_CPP_EXP(exp_autosave_level_loaded), FT_CPP_EXP(exp_autosave_enabled),
    FT_CPP(exp_display_init), FT_CPP(exp_display_frame), FT_CPP(exp_frame_begin), FT_CPP(exp_frame_end), FT_CPP(exp_level_loaded),
};

// [Debug] RustHost (0 the C++ above, 1 the Rust); always 1 when the C++ is retired.
int ft_host()
{
#ifdef RUST_HOST_FEATURES_RETIRED
    return 1;
#else
    return modern_rust_host();
#endif
}

#ifdef EXPERIMENTAL_BUILD
#ifndef RUST_HOST_FEATURES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ft_experimental() { return 1; }
#endif
#else
int ft_experimental() { return 0; }
#endif

// The Rust's experimental.log writer (features/config.rs).
int rs_ft_log_enabled();
void rs_ft_log_line(const char *line);

// The constants the Rust needs, in the order of features/sys.rs's K_* indices.
extern const long long ft_consts[];
const long long ft_consts[] = {
    GF_SINGLE_PLAYER, GF_MULTIPLAYER, GF_CUTSCENE, GF_CONVERSATION, GF_NO_INPUT, GF_PARTY_DEAD, GF_ESCAPE_CUTSCENE, GF_NO_RENDER,
    GF_NO_CLEAR, GF_NO_FLIP, GF_SCREENSHOT, MAX_BITMAPS, GR_OPENGL, GR_DIRECT3D, GR_GLIDE, MAX_TIME, (long long)sizeof(EAXLISTENERPROPERTIES),
    GR_CENTER_X, 0x7f7f7f7f,
};

// ---- game values through C++ types ----
// gameopts.cpp
void ft_set_camera_zoom_max(float v) { camera_zoom_max = v; }
void ft_skip_intro_movies() { play_intro_movies = false; }
#ifndef RUST_HOST_FEATURES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ft_resolution_height() { return resolution_table[resolution_index][1]; }
#endif
void ft_set_print_screen_targa() { Print_screen_as_targa = true; }

// levelreverb.cpp: the file through the File class (disk, then packfiles); 0 when it does not open, else 1 and the read's result.
int ft_reverb_read(const char *name, char *text, int max, int *n)
{
    File f;
    if (f.open(name, 1, path_internal_copy) < 0)
        return 0;
    *n = f.read(text, max, 0, 0);
    f.close();
    return 1;
}
int ft_snd_is_eax_enabled() { return snd_is_eax_enabled() ? 1 : 0; }
#ifndef RUST_HOST_FEATURES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ft_eax_set_listener_props(void *p) { eax_set_listener_props((EAXLISTENERPROPERTIES *)p); }
#endif

// cheats.cpp
int ft_key_parse(const char *name) { return KeyParse(name); }   // SummonerFix's shared header (C), kept as it is
#ifndef RUST_HOST_FEATURES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ft_gameseq_state_cur() { return gameseq_state_cur; }
int *ft_party_gold() { return &party_gold; }
#endif
int *ft_cur_player_skill_points()   // NULL without a selected character or its Player record
{
    if (!cur_character)
        return NULL;
    Player *p = player_from_handle(cur_character->handle);
    return p ? &p->skill_points : NULL;
}
int ft_has_cur_character() { return cur_character ? 1 : 0; }

// widescreen.cpp
#ifndef RUST_HOST_FEATURES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ft_interface_cur_screen() { return interface_cur_screen; }
int *ft_game_mouse_x() { return &game_mouse_x; }
float *ft_gr_aspect() { return &gr_screen.aspect; }
int ft_gr_mode() { return gr_screen.mode; }
#endif

// hires.cpp
#ifndef RUST_HOST_FEATURES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void *ft_packfile_find(const char *filename) { return packfile_find(filename); }
#endif
int ft_packfile_read_header(void *entry, unsigned char *hdr, int n)   // -1 when packfile_fopen fails, else what packfile_fread got
{
    PackfileEntry *e = (PackfileEntry *)entry;
    if (!packfile_fopen(e))
        return -1;
    int got = packfile_fread(hdr, 1, n, e, 0);
    packfile_fclose(e);
    return got;
}
void ft_bm_real_size(int index, int *w, int *h)
{
    *w = bm_bitmaps[index].width;
    *h = bm_bitmaps[index].height;
}
int ft_file_find_any(const char *name)
{
    File file;
    return file.find(name, PATH_ANY) ? 1 : 0;
}
#ifndef RUST_HOST_FEATURES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
const char *ft_font_filename(struct Font *f) { return f->filename; }
#endif
void ft_font_atlas(struct Font *f, int *w, int *h)
{
    *w = f->bm_width;
    *h = f->bm_height;
}
void ft_font_set_bm(struct Font *f, int bm) { f->bm_handle = bm; }

// autosave.cpp
#ifndef RUST_HOST_FEATURES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ft_game_flags() { return game_flags; }
#endif
void ft_game_flags_or(int bits) { game_flags |= bits; }
#ifndef RUST_HOST_FEATURES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ft_gameseq_state_pending() { return gameseq_state_pending ? 1 : 0; }
int ft_game_frozen() { return game_frozen ? 1 : 0; }
#endif
int ft_savegame_pending_load() { return savegame_state.pending_load_length() ? 1 : 0; }
#ifndef RUST_HOST_FEATURES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ft_ui_input_locked() { return ui_input_locked ? 1 : 0; }
#endif
int ft_ui_using_item() { return (ui_using_list_item || ui_using_equipped_item) ? 1 : 0; }
#ifndef RUST_HOST_FEATURES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int ft_cur_level_index() { return cur_level_index; }
const char *ft_level_filename() { return level_filename; }
float ft_level_time() { return level_time; }
float ft_reported_frametime() { return reported_frametime; }
#endif
#ifndef RUST_HOST_FEATURES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void ft_conversation_save_state() { conversation_db.save_state(); }
#endif
int ft_savegame_write(const char *filename, const char *description) { return savegame_state.write(filename, 0, description) ? 1 : 0; }
int ft_hud_message_free() { return (!hud_message_timer.valid() || hud_message_timer.elapsed()) ? 1 : 0; }
// The *.sav files of the savegame folder (flags 4: with the extension, unsorted), each handed to each(ctx, name, time) in the list's
// order, then freed as autosave_pick_slot frees them. Returns the count.
int ft_find_saves(void (*each)(void *ctx, const char *name, long long time), void *ctx)
{
    file_find_list list;
    file_find_node *node;
    int count = 0;

    file_find_files(&list, path_savegame, "*.sav", 4, 0);
    for (node = list.next; node != (file_find_node *)&list; node = node->next) {
        count++;
        each(ctx, node->name, (long long)node->time);
    }
    while (list.next != (file_find_node *)&list) {
        node = list.next;
        list.next = node->next;
        delete node;
    }
    list.next = list.prev = (file_find_node *)&list;
    return count;
}

// display.cpp
#ifndef RUST_HOST_FEATURES_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
float *ft_interface_view_fov() { return &interface_view_fov; }
float *ft_min_reported_frametime() { return &min_reported_frametime; }
float ft_max_reported_frametime() { return max_reported_frametime; }
int ft_realtime_ticker() { return Timestamp_realtime_ticker; }
float ft_fps() { return fps; }
int ft_levelrender_list_cap() { return levelrender_list_cap; }
#endif
void ft_levelrender_counts(int *sorted, int *opaque, int *attach)
{
    *sorted = levelrender_sort_count;
    *opaque = levelrender_opaque_count;
    *attach = levelrender_attach_count;
}

// exp_hooks.cpp: the lists (exp_module_hooks.h).
void ft_module_frames() { exp_module_frames(); }
void ft_instrument_frames() { exp_instrument_frames(); }
void ft_module_level_loaded(int ok) { exp_module_level_loaded(ok != 0); }
void ft_instrument_level_loaded(int ok) { exp_instrument_level_loaded(ok != 0); }

} // extern "C"

// exp_log, public (experimental.h): formatted here; written by the C++ reference (RustHost=0) or the Rust.
void exp_log(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
#ifndef RUST_HOST_FEATURES_RETIRED
    if (!ft_host()) {
        cpp_exp_vlog(fmt, ap);
        va_end(ap);
        return;
    }
#endif
    if (rs_ft_log_enabled()) {
        char line[1024];
        _vsnprintf(line, sizeof line - 1, fmt, ap);
        line[sizeof line - 1] = 0;
        rs_ft_log_line(line);
    }
    va_end(ap);
}

#endif // RUST_HOST_FEATURES_RETIRED
#endif // RUST_HOST_FEATURES
