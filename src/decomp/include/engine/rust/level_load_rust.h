// engine/rust/level_load_rust.h - the Rust port's module level_load (round 10, 2026-12-18; src/rust/notes/level_load.md):
// game/s3d.cpp, game/unnamed_alt_textures_0x4aac10.cpp, game/unnamed_frame_0x4323e0.cpp. Not original code. Only with
// RUST_LEVEL_LOAD (tools/link-build.mjs --rust / --rust-check).
//
// - The C++ reference bodies: the functions other units call are cpp_<name> (rename windows in the units). The loader's
//   readers (s3d_read_*, s3d_alloc_level_arrays ...) have no caller outside s3d.cpp and keep their names: they run only
//   under cpp_level_load_s3d.
// - The world calls level_load_w_*: the Rust calls them; in --rust-check the units do too (the macros at the end, only for
//   a unit that defines LEVEL_LOAD_UNIT). Outside a comparison they make the call; in one the C++ side makes and records
//   it and the Rust side replays it (modern/rust_level_load.cpp).
#ifndef ENGINE_RUST_LEVEL_LOAD_RUST_H
#define ENGINE_RUST_LEVEL_LOAD_RUST_H

#include <stddef.h>
#include "vsdk/vsdk.h"
#include "vsdk/gr/gr.h"
#include "vsdk/vfile/file.h"
#include "vsdk/parse/parse.h"
#include "vsdk/os/memory.h"
#include "engine/s3d/s3d.h"
#include "engine/rendering/levelrender.h"
#include "engine/characterinfo/characterinfo.h"

// The 61 functions, in the order of the Rust's counters (level_load.rs, fns!).
#define LEVEL_LOAD_FUNCTIONS(X)                                                                                          \
    X(CMD_TEST_MESHES, "cmd_test_meshes_on_load") X(CMD_LOAD_LIGHTMAPS, "cmd_load_lightmaps")                            \
    X(CMD_P3D, "cmd_p3d_files") X(LMAP_RESET_HANDLER, "ccmd_lmap_reset_handler") X(LMAP_RESET_ALL, "lmap_reset_all")     \
    X(LMAP_OFF_HANDLER, "ccmd_lmap_off_handler") X(LMAP_OFF_ALL, "lmap_off_all") X(LEVEL_CLEAR, "s3d_level_clear")       \
    X(LEVEL_LOAD, "level_load_s3d") X(READ_GEOMETRY, "s3d_read_geometry") X(READ_MESHES, "s3d_read_meshes")              \
    X(LOAD_LIGHTMAP, "s3d_load_lightmap") X(READ_VERTEX_SET, "s3d_read_vertex_set")                                      \
    X(READ_NAVPOINT, "s3d_read_navpoint") X(READ_NAMED_PATH, "s3d_read_named_path") X(READ_LIGHT, "s3d_read_light")      \
    X(READ_VIS_SET, "s3d_read_vis_set") X(READ_TEXTURE_NAMES, "s3d_read_texture_names")                                  \
    X(READ_HEADER, "s3d_read_header") X(MARK_ALPHA, "s3d_mark_alpha_meshes") X(LOAD_TEXTURES, "s3d_load_textures")       \
    X(ALLOC, "s3d_alloc_level_arrays") X(LEVEL_FREE, "level_free_s3d") X(PAGE_IN, "level_page_in_textures")              \
    X(READ_FACE, "s3d_read_face") X(READ_FACES, "s3d_read_faces") X(READ_MESH_REF, "s3d_read_mesh_ref")                  \
    X(READ_MESH_REFS, "s3d_read_mesh_refs") X(READ_BOX, "s3d_read_box") X(READ_BOXES, "s3d_read_boxes")                  \
    X(DOOR_CLEAR3, "s3d_door_clear3") X(READ_DOOR, "s3d_read_door") X(READ_COLOR, "s3d_read_color_record")               \
    X(READ_TEXTURED, "s3d_read_textured_record") X(READ_TEXTURED_S, "s3d_read_textured_records")                         \
    X(ALT_PARSE, "alt_textures_parse_table") X(ALT_FREE, "alt_textures_free") X(ALT_FIND, "alt_textures_find")           \
    X(ALT_FIND_ENTRY, "alt_textures_find_entry") X(CMD_FRAMERATE, "cmd_show_framerate")                                  \
    X(SCREENSHOT_HOOK, "screenshot_debug_hook") X(SCREENSHOT, "screenshot_save") X(PAUSE, "game_pause")                  \
    X(UNPAUSE, "game_unpause") X(POLL, "PollInputEvents") X(UI_POLL, "ui_poll_and_process")                              \
    X(INPUT_FLUSH, "input_flush") X(FRAME_END, "FrameEnd") X(LOADING_ICON, "draw_loading_icon")                          \
    X(PAUSE_DEC, "game_pause_count_dec") X(PAUSE_INC, "game_pause_count_inc") X(IS_PAUSED, "game_is_paused")             \
    X(LOAD_CURSORS, "gameplay_load_cursors") X(CURSOR_TYPE, "cursor_set_type") X(CURSOR_DRAW, "cursor_draw")             \
    X(INPUT_OFF, "script_disable_player_input") X(INPUT_ON, "script_enable_player_input")                                \
    X(CMD_HUD_INFO, "cmd_show_hud_info") X(CMD_TARGA, "cmd_targa") X(CMD_NET_STATS, "cmd_net_stats")                     \
    X(CMD_GR_INFO, "cmd_gr_info")
enum {
#define LL_ENUM(id, name) LL_F_##id,
    LEVEL_LOAD_FUNCTIONS(LL_ENUM)
#undef LL_ENUM
    LL_F_COUNT
};
extern "C" unsigned long long rs_level_load_counters[LL_F_COUNT];

// ---- The C++ reference bodies -----------------------------------------------------------------------------------------
#define LEVEL_LOAD_VOID0(X)                                                                                              \
    X(CMD_TEST_MESHES, cmd_test_meshes_on_load) X(CMD_LOAD_LIGHTMAPS, cmd_load_lightmaps) X(CMD_P3D, cmd_p3d_files)      \
    X(CMD_FRAMERATE, cmd_show_framerate) X(CMD_HUD_INFO, cmd_show_hud_info) X(CMD_TARGA, cmd_targa)                      \
    X(CMD_NET_STATS, cmd_net_stats) X(CMD_GR_INFO, cmd_gr_info) X(SCREENSHOT, screenshot_save)                           \
    X(UNPAUSE, game_unpause) X(INPUT_FLUSH, input_flush) X(FRAME_END, FrameEnd) X(LOADING_ICON, draw_loading_icon)       \
    X(PAUSE_DEC, game_pause_count_dec) X(PAUSE_INC, game_pause_count_inc) X(LOAD_CURSORS, gameplay_load_cursors)         \
    X(INPUT_OFF, script_disable_player_input) X(INPUT_ON, script_enable_player_input)
#define LL_DECL(id, name) void name(); void cpp_##name(); extern "C" void rs_level_load_##name();
LEVEL_LOAD_VOID0(LL_DECL)
#undef LL_DECL
void ccmd_lmap_reset_handler();
void ccmd_lmap_off_handler();
void cpp_ccmd_lmap_reset_handler();
void cpp_ccmd_lmap_off_handler();
void cpp_lmap_reset_all();
void cpp_lmap_off_all();
int cpp_level_load_s3d(const char *filename, s3d_level *level, int names_size);
void cpp_level_free_s3d(s3d_level *level);
void cpp_level_page_in_textures();
void cpp_alt_textures_parse_table();
void cpp_alt_textures_free();
void *cpp_alt_textures_find(const char *base, int *count);
void *cpp_alt_textures_find_entry(const char *base, const char *name);
void cpp_screenshot_debug_hook(const char *message);
void cpp_game_pause(int a, int b);
int cpp_PollInputEvents();
int cpp_ui_poll_and_process(void (*key_handler)(int key), bool process_ui);
bool cpp_game_is_paused();
void cpp_cursor_set_type(int bm);
void cpp_cursor_draw(int x, int y);

// ---- The Rust -----------------------------------------------------------------------------------------------------------
extern "C" {
void rs_level_load_lmap_reset_handler();
void rs_level_load_lmap_off_handler();
void rs_level_load_lmap_reset_all();
void rs_level_load_lmap_off_all();
int rs_level_load_level_load_s3d(File *f, const char *filename, s3d_level *level, int names_size);
void rs_level_load_level_free_s3d(s3d_level *level);
void rs_level_load_level_page_in_textures();
void rs_level_load_alt_textures_parse_table(TextFile *tf);
void rs_level_load_alt_textures_free();
void *rs_level_load_alt_textures_find(const char *base, int *count);
void *rs_level_load_alt_textures_find_entry(const char *base, const char *name);
void rs_level_load_screenshot_debug_hook(const char *message);
void rs_level_load_game_pause(int a, int b);
int rs_level_load_PollInputEvents();
int rs_level_load_ui_poll_and_process(void (*key_handler)(int key), bool process_ui);
bool rs_level_load_game_is_paused();
void rs_level_load_cursor_set_type(int bm);
void rs_level_load_cursor_draw(int x, int y);
// The readers one by one (the difftest calls them; in the game they run inside rs_level_load_level_load_s3d).
void rs_level_load_s3d_read_geometry(s3d_level *level, s3d_geometry *g, File *f);
void rs_level_load_s3d_read_meshes(s3d_level *level, lobj *mesh, File *f);
void rs_level_load_s3d_read_vertex_set(s3d_level *level, s3d_vertex_set *rec, File *f);
void rs_level_load_s3d_read_navpoint(s3d_level *level, s3d_navpoint *np, File *f);
void rs_level_load_s3d_read_named_path(s3d_level *level, s3d_named_path *rec, File *f);
void rs_level_load_s3d_read_light(s3d_light *rec, File *f);
void rs_level_load_s3d_read_vis_set(s3d_level *level, s3d_vis_set *rec, File *f);
void rs_level_load_s3d_read_texture_names(s3d_level *level, File *f);
bool rs_level_load_s3d_read_header(s3d_level *level, File *f);
int rs_level_load_s3d_read_door(s3d_level *level, File *f, door_info *door);
void rs_level_load_s3d_read_color_record(File *f, s3d_color_record *rec);
int rs_level_load_s3d_read_textured_record(File *f, s3d_textured_record *rec);
int rs_level_load_s3d_read_textured_records(File *f, s3d_textured_record *recs, unsigned int count);
int rs_level_load_s3d_read_face(File *f, s3d_face *face);
int rs_level_load_s3d_read_faces(File *f, s3d_face *faces, int count);
int rs_level_load_s3d_read_mesh_ref(File *f, lobj *mesh, lobj_face *ref);
int rs_level_load_s3d_read_mesh_refs(File *f, lobj *mesh, lobj_face *refs, unsigned int count);
int rs_level_load_s3d_read_box(File *f, s3d_box *box);
int rs_level_load_s3d_read_boxes(File *f, s3d_box *boxes, unsigned int count);

// ---- The world calls (modern/rust_level_load.cpp) ------------------------------------------------------------------------
void level_load_w_effects_reset_level();
int level_load_w_progress_update(int flags);
int level_load_w_bm_load(const char *name, int path, int flags);
int level_load_w_bm_create(int format, int w, int h, void *data, void *palette, int a);
void level_load_w_gr_page_in(int bm, int flags);
int level_load_w_bm_get_data(int bm, void **data, void **palette);
void level_load_w_bm_unlock(int bm);
void level_load_w_bm_release(int bm);
int level_load_w_level_add_navpoint(s3d_navpoint *np);
void level_load_w_printf(const char *fmt, const char *a);
void level_load_w_process_command(int types);
void level_load_w_print_to_console(const char *s, int flags);
void level_load_w_file_find_files(file_find_list *list, int path, const char *pattern, int flags, void *cb);
void level_load_w_gr_screenshot(const char *name, int format, int path);
void level_load_w_snd_pause_all(int a, int b);
void level_load_w_snd_unpause_all();
void level_load_w_IncrementPauseCounter();
void level_load_w_DecrementPauseCounter();
void level_load_w_increase_animation_pause_counter();
void level_load_w_decrease_animation_pause_counter();
void level_load_w_multi_set_netgame_state(int now);
int level_load_w_os_foreground();
void level_load_w_os_poll();
void level_load_w_timer_wait(int ms);
void level_load_w_gr_set_alpha_test(int on);
int level_load_w_key_inkey();
int level_load_w_key_get_press_count(int key);
int level_load_w_mouse_was_pressed(int button);
void level_load_w_gameseq_set_state(int state);
int level_load_w_gameseq_get_state();
void level_load_w_mp_player_disconnected(int reason, int quit);
void level_load_w_key_flush();
void level_load_w_mouse_flush();
int level_load_w_ui_process(int key, int flag);
void level_load_w_key_handler(void (*f)(int key), int key);
void level_load_w_gr_get_string_size(int *w, int *h, const char *s, int len, int font);
int level_load_w_gr_get_font_height(int font);
void level_load_w_gr_set_color(int r, int g, int b, int a);
void level_load_w_gr_rect(int x, int y, int w, int h, unsigned mode, float z);
void level_load_w_gr_string(int x, int y, const char *s, int font, unsigned mode);
void level_load_w_gr_reset_clip();
int level_load_w_interface_get_screen();
int level_load_w_gr_screen_width();
int level_load_w_gr_screen_height();
void level_load_w_mouse_get_pos(int *x, int *y, int *z);
void level_load_w_debug_noop_frame_end(int a, int b, int c);
void level_load_w_gr_flip();
void level_load_w_snd_do_frame();
void level_load_w_gr_bitmap(int bm, int x, int y, unsigned mode);
void level_load_w_gr_bitmap_stretched(int bm, int x, int y, int w, int h, int sx, int sy, int sw, int sh, unsigned mode);
void level_load_w_bm_get_dimensions(int bm, int *w, int *h);
}
static inline unsigned level_load_mode_bits(gr::Mode m) { return (unsigned)m.value; }
namespace gr { static inline void level_load_reset_clip() { level_load_w_gr_reset_clip(); } }

// ---- The units' world calls in the check build ----------------------------------------------------------------------------
#if defined(LEVEL_LOAD_UNIT) && defined(RUST_LEVEL_LOAD_CHECK)
// s3d.cpp
#define effects_reset_level() level_load_w_effects_reset_level()
#define progress_update(f) level_load_w_progress_update(f)
#define bm_load(n, p, f) level_load_w_bm_load(n, p, f)
#define bm_create(f, w, h, d, p, a) level_load_w_bm_create(f, w, h, d, p, a)
#define gr_page_in(b, f) level_load_w_gr_page_in(b, f)
#define bm_get_data(b, d, p) level_load_w_bm_get_data(b, d, p)
#define bm_unlock(b) level_load_w_bm_unlock(b)
#define bm_release(b) level_load_w_bm_release(b)
#define level_add_navpoint(np) level_load_w_level_add_navpoint(np)
static inline void level_load_unit_printf(const char *fmt, const char *a = NULL) { level_load_w_printf(fmt, a); }
#define printf level_load_unit_printf
#define process_command(t) level_load_w_process_command(t)
#define print_to_console(s, f) level_load_w_print_to_console(s, f)
// unnamed_frame_0x4323e0.cpp
#define file_find_files(l, p, n, f, c) level_load_w_file_find_files(l, p, n, f, c)
#define gr_screenshot(n, f, p) level_load_w_gr_screenshot(n, f, p)
#define snd_pause_all(a, b) level_load_w_snd_pause_all(a, b)
#define snd_unpause_all() level_load_w_snd_unpause_all()
#define IncrementPauseCounter() level_load_w_IncrementPauseCounter()
#define DecrementPauseCounter() level_load_w_DecrementPauseCounter()
#define increase_animation_pause_counter() level_load_w_increase_animation_pause_counter()
#define decrease_animation_pause_counter() level_load_w_decrease_animation_pause_counter()
#define multi_set_netgame_state(n) level_load_w_multi_set_netgame_state(n)
#define os_foreground() level_load_w_os_foreground()
#define os_poll() level_load_w_os_poll()
#define timer_wait(ms) level_load_w_timer_wait(ms)
#define gr_set_alpha_test(b) level_load_w_gr_set_alpha_test(b)
#define key_inkey() level_load_w_key_inkey()
#define key_get_press_count(k) level_load_w_key_get_press_count(k)
#define mouse_was_pressed(b) level_load_w_mouse_was_pressed(b)
#define gameseq_set_state(s) level_load_w_gameseq_set_state(s)
#define gameseq_get_state() level_load_w_gameseq_get_state()
#define mp_player_disconnected(r, q) level_load_w_mp_player_disconnected(r, q)
#define key_flush() level_load_w_key_flush()
#define mouse_flush() level_load_w_mouse_flush()
#define ui_process(k, f) level_load_w_ui_process(k, f)
#define key_handler(k) level_load_w_key_handler(key_handler, k)     /* ui_poll_and_process's parameter */
#define gr_get_string_size(w, h, s, l, f) level_load_w_gr_get_string_size(w, h, s, l, f)
#define gr_get_font_height(f) level_load_w_gr_get_font_height(f)
#define gr_set_color(r, g, b, a) level_load_w_gr_set_color(r, g, b, a)
#define gr_rect(x, y, w, h, m, z) level_load_w_gr_rect(x, y, w, h, level_load_mode_bits(m), z)
#define gr_string(x, y, s, f, m) level_load_w_gr_string(x, y, s, f, level_load_mode_bits(m))
#define reset_clip() level_load_reset_clip()
#define interface_get_screen() level_load_w_interface_get_screen()
#define gr_screen_width() level_load_w_gr_screen_width()
#define gr_screen_height() level_load_w_gr_screen_height()
#define mouse_get_pos(x, y, z) level_load_w_mouse_get_pos(x, y, z)
#define debug_noop_frame_end(a, b, c) level_load_w_debug_noop_frame_end(a, b, c)
#define gr_flip() level_load_w_gr_flip()
#define snd_do_frame() level_load_w_snd_do_frame()
#define gr_bitmap(b, x, y, m) level_load_w_gr_bitmap(b, x, y, level_load_mode_bits(m))
#define gr_bitmap_stretched(b, x, y, w, h, sx, sy, sw, sh, m)                                                            \
    level_load_w_gr_bitmap_stretched(b, x, y, w, h, sx, sy, sw, sh, level_load_mode_bits(m))
#define bm_get_dimensions(b, w, h) level_load_w_bm_get_dimensions(b, w, h)
#endif

// ---- The layouts the Rust mirrors (level_load/decl.rs holds the same numbers) ------------------------------------------------
#define LL_SIZE(T, n) static_assert(sizeof(T) == n, "level_load_rust.h: the size of " #T)
#define LL_AT(T, f, n) static_assert(offsetof(T, f) == n, "level_load_rust.h: " #T "::" #f)
LL_SIZE(StringPool, 24);
LL_SIZE(s3d_face, 20);
LL_SIZE(s3d_box, 24);
LL_SIZE(s3d_geom_block, 32);
LL_SIZE(s3d_geometry, 136);
LL_AT(s3d_geometry, num_faces, 48);
LL_AT(s3d_geometry, _unk24, 64);
LL_AT(s3d_geometry, block, 88);
LL_AT(s3d_geometry, _unk4c, 120);
LL_AT(s3d_geometry, _unk50, 128);
LL_SIZE(s3d_vertex_set, 24);
LL_SIZE(s3d_navpoint, 56);
LL_SIZE(s3d_named_path, 24);
LL_SIZE(s3d_light, 76);
LL_SIZE(s3d_vis_set, 24);
LL_AT(s3d_vis_set, count, 8);
LL_AT(s3d_vis_set, indices, 16);
LL_SIZE(s3d_color_record, 16);
LL_SIZE(s3d_door_name, 16);
LL_SIZE(s3d_textured_record, 40);
LL_AT(s3d_textured_record, weights, 32);
LL_SIZE(lobj_face, 8);
LL_SIZE(lobj, 144);
LL_AT(lobj, pos, 40);
LL_AT(lobj, vertex_rgb, 128);
LL_AT(lobj, layers, 136);
LL_SIZE(door_info, 152);
LL_AT(door_info, timer, 68);
LL_AT(door_info, _unk48, 72);
LL_AT(door_info, state, 84);
LL_AT(door_info, lock, 88);
LL_AT(door_info, _unk5c, 92);
LL_AT(door_info, open_sound, 96);
LL_AT(door_info, close_sound, 112);
LL_AT(door_info, _unk78, 128);
LL_AT(sound_ref, handle, 8);
LL_AT(sound_ref, params, 12);
LL_SIZE(s3d_level, 368);
LL_AT(s3d_level, names, 8);
LL_AT(s3d_level, filename, 32);
LL_AT(s3d_level, num_geometry, 40);
LL_AT(s3d_level, num_meshes, 56);
LL_AT(s3d_level, meshes, 64);
LL_AT(s3d_level, texture_names, 240);
LL_AT(s3d_level, num_pool_faces, 252);
LL_AT(s3d_level, face_pool, 280);
LL_AT(s3d_level, byte_pool, 344);
LL_AT(s3d_level, ambient, 356);
LL_SIZE(Mempool, 32);
LL_AT(Mempool, offset, 12);
LL_SIZE(alt_texture_set, 0x2d4);
LL_AT(alt_texture_set, bitmaps, 0x2c);
LL_AT(alt_texture_set, count, 0x68);
LL_AT(alt_texture_set, names, 0x6a);
LL_SIZE(file_find_node, 72);
LL_AT(file_find_node, name, 16);
LL_SIZE(TextFilePosition, 16);
LL_SIZE(GameTimer, 4);
#undef LL_SIZE
#undef LL_AT

#endif // ENGINE_RUST_LEVEL_LOAD_RUST_H
