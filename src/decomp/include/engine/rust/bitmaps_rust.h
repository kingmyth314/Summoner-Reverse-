// engine/rust/bitmaps_rust.h - the Rust port, round 11, module bitmaps (docs/future/rust-port.md, src/rust/notes/bitmaps.md,
// 2026-12-19): the bitmap table (vsdk/bmpman.cpp), the picture files (vsdk/targautils.cpp) and the JPEG writer
// (vsdk/unnamed_jpeg_write_0x5565e0.cpp) also written in Rust (src/rust/pathfinding/src/bitmaps.rs), for the 64-bit player
// build only. Not original source. Used only with RUST_BITMAPS (tools/link-build.mjs --rust / --rust-check, clang x64).
// With RUST_BITMAPS each ported function sits in a window that renames its definition to cpp_<name>; the calls inside the
// bodies keep the public names, which modern/rust_bitmaps.cpp defines. The units' data stays C++'s.
// Check build (BITMAPS_UNIT, the three units only): the bodies' File calls, allocations, deletes and calls into the
// renderer go through the glue's shims, which record them; the Rust replays them.
#ifndef ENGINE_RUST_BITMAPS_RUST_H
#define ENGINE_RUST_BITMAPS_RUST_H

#include <stddef.h>
#include "vsdk/vsdk.h"
#include "vsdk/vfile/file.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/bmpman/targautils.h"

#ifdef _WIN64
// The layout the Rust mirrors (bitmaps/port.rs asserts the same numbers).
static_assert(sizeof(bitmap_entry) == 104 && offsetof(bitmap_entry, width) == 12 && offsetof(bitmap_entry, type) == 20
              && offsetof(bitmap_entry, num_levels) == 32 && offsetof(bitmap_entry, data) == 40
              && offsetof(bitmap_entry, frames_per_ms) == 48 && offsetof(bitmap_entry, palette) == 56
              && offsetof(bitmap_entry, next) == 64 && offsetof(bitmap_entry, prev) == 72
              && offsetof(bitmap_entry, lock_count) == 80 && offsetof(bitmap_entry, total_bytes) == 84
              && offsetof(bitmap_entry, path_id) == 88 && offsetof(bitmap_entry, reduced) == 92
              && offsetof(bitmap_entry, mark_count) == 96, "bitmaps_rust: bitmap_entry");
#endif

// The ported functions, in the order of bitmaps.rs's ids: X(id, public name).
#define BITMAPS_FUNCTIONS(X)                                                                                             \
    X(CMD_LOAD_MIPMAPS, cmd_load_mipmaps) X(CMD_CHANGE_TEXTURE_RES, cmd_change_texture_res)                              \
    X(CALC_NUM_PIXELS, bm_calc_num_pixels) X(READ_VBM_HEADER, bm_read_vbm_header) X(SET_MARK, bm_set_mark)               \
    X(RELEASE_FROM_MARK, bm_release_from_mark) X(HASH_INSERT, bm_hash_insert) X(CLOSE, bm_close)                         \
    X(FREE_DATA, bm_free_data) X(HANDLE_TO_INDEX, bm_handle_to_index) X(SET_REDUCE_TEXTURES, bm_set_reduce_textures)     \
    X(SET_REDUCED, bm_set_reduced) X(INIT, bm_init) X(FREE_ENTRY, bm_free_entry) X(BYTES_PER_PIXEL, bm_bytes_per_pixel)  \
    X(BITS_PER_PIXEL, bm_bits_per_pixel) X(GET_NUM_FRAMES, bm_get_num_frames)                                            \
    X(GET_CURRENT_FRAME, bm_get_current_frame) X(FIND, bm_find) X(HASH_NAME, bm_hash_name) X(LOAD, bm_load)              \
    X(LOAD_INTERNAL, bm_load_internal) X(READ_HEADER, bm_read_header) X(GET_TYPE_FROM_EXT, bm_get_type_from_ext)         \
    X(ALLOC_ENTRY, bm_alloc_entry) X(ALLOC_ENTRIES, bm_alloc_entries) X(PREFER_VBM, bm_prefer_vbm)                       \
    X(CREATE_MISSING, bm_create_missing) X(RELOAD, bm_reload) X(REPLACE_FILE, bm_replace_file)                           \
    X(IS_VALID_SIZE, bm_is_valid_size) X(GET_DIMENSIONS, bm_get_dimensions) X(GET_MIPMAP_INFO, bm_get_mipmap_info)       \
    X(GET_FORMAT, bm_get_format) X(HAS_ALPHA, bm_has_alpha) X(GET_DATA, bm_get_data) X(LOCK, bm_lock)                    \
    X(LOCK_TGA, bm_lock_tga) X(LOCK_VBM, bm_lock_vbm) X(LOCK_PCX, bm_lock_pcx) X(LOCK_M2V, bm_lock_m2v)                  \
    X(UNLOCK, bm_unlock) X(GET_FILENAME, bm_get_filename) X(RELEASE, bm_release) X(CREATE, bm_create)                    \
    X(SET_PRELOAD_ON_LOAD, bm_set_preload_on_load) X(IMIN, imin) X(TGA_RLE_ENCODE_ROW, tga_rle_encode_row)               \
    X(TGA_CONVERT_PIXELS, tga_convert_pixels) X(BYTES_EQUAL, bytes_equal) X(TGA_READ_HEADER, tga_read_header)            \
    X(TGA_RLE_DECODE, tga_rle_decode) X(COPY_PIXELS_ADVANCE, copy_pixels_advance) X(TGA_READ_BITMAP, tga_read_bitmap)    \
    X(PCX_READ_HEADER, pcx_read_header) X(PCX_READ_BITMAP, pcx_read_bitmap) X(M2V_READ_HEADER, m2v_read_header)          \
    X(M2V_READ_BITMAP, m2v_read_bitmap) X(IMAGE_ERROR_STRING, bm_image_error_string) X(JPEG_WRITE_FILE, jpeg_write_file)
enum {
#define BM_ID(id, name) BMF_##id,
    BITMAPS_FUNCTIONS(BM_ID)
#undef BM_ID
    BMF_COUNT,
    BMF_EV_NAME_CUT = BMF_COUNT,          // events: a name cut to its buffer
    BMF_EV_JPEG_TALL,                     // a JPEG taller than the original's 1,024-row table (C290)
    BMF_SLOTS
};

int imin(int a, int b);

// ---- The C++ reference bodies (the units compiled with RUST_BITMAPS) -----------------------------------------------------
void cpp_cmd_load_mipmaps();
void cpp_cmd_change_texture_res();
int cpp_bm_calc_num_pixels(int w, int h, int num_levels);
void cpp_bm_read_vbm_header(const char *name, int *w, int *h, int *format, int *num_frames, int *num_levels, int *fps, int path_id);
void cpp_bm_set_mark();
void cpp_bm_release_from_mark();
void cpp_bm_hash_insert(bitmap_entry *e);
void cpp_bm_close();
void cpp_bm_free_data(int bm, bool force);
int cpp_bm_handle_to_index(int bm);
void cpp_bm_set_reduce_textures(bool reduce);
void cpp_bm_set_reduced(int bm, bool reduce);
void cpp_bm_init();
void cpp_bm_free_entry(int index);
int cpp_bm_bytes_per_pixel(int format);
int cpp_bm_bits_per_pixel(int format);
int cpp_bm_get_num_frames(int bm, float *anim_secs);
int cpp_bm_get_current_frame(int bm);
int cpp_bm_find(const char *name);
int cpp_bm_hash_name(const char *name);
int cpp_bm_load(const char *name, int path_id, int unk);
int cpp_bm_load_internal(const char *name, int path_id, int force_new);
int cpp_bm_read_header(const char *name, int *w, int *h, int *format, int *num_levels, int *num_frames, int *fps, int *size, int path_id);
int cpp_bm_get_type_from_ext(const char *name);
bitmap_entry *cpp_bm_alloc_entry();
bitmap_entry *cpp_bm_alloc_entries(int count);
void cpp_bm_prefer_vbm(char *name, int *handle, int path_id);
int cpp_bm_create_missing(const char *name);
int cpp_bm_reload(int bm);
int cpp_bm_replace_file(int bm, const char *name, int path_id);
bool cpp_bm_is_valid_size(int w, int h);
void cpp_bm_get_dimensions(int bm, int *w, int *h);
void cpp_bm_get_mipmap_info(int bm, int *w, int *h, int *num_pixels, int *num_levels);
int cpp_bm_get_format(int bm);
bool cpp_bm_has_alpha(int bm);
int cpp_bm_get_data(int bm, void **data, void **palette);
int cpp_bm_lock(int bm, ubyte **data, ubyte **palette);
bool cpp_bm_lock_tga(int index);
void cpp_bm_lock_vbm(int index);
bool cpp_bm_lock_pcx(int index);
bool cpp_bm_lock_m2v(int index);
void cpp_bm_unlock(int bm);
const char *cpp_bm_get_filename(int bm);
void cpp_bm_release(int bm);
int cpp_bm_create(int format, int w, int h, void *data, void *palette, int a6);
void cpp_bm_set_preload_on_load(int on);
int cpp_imin(int a, int b);
int cpp_tga_rle_encode_row(ubyte *dst, ubyte *src, int dst_bpp, int src_bpp, int row_bytes);
int cpp_tga_convert_pixels(ubyte *dst, ubyte *src, int count, int src_bpp, int dst_bpp);
int cpp_bytes_equal(ubyte *a, ubyte *b, int n);
int cpp_tga_read_header(const char *name, int *w, int *h, int *bpp, void *unused1, void *unused2, int path_id);
int cpp_tga_rle_decode(ubyte *dst, ubyte *src, int num_pixels, int pixel_size);
void cpp_copy_pixels_advance(int n, ubyte **dst, ubyte **src, int size);
int cpp_tga_read_bitmap(const char *name, ubyte *data, ubyte *palette, int unused, int path_id);
int cpp_pcx_read_header(const char *name, int *w, int *h, int *bpp, ubyte *palette, int path_id);
int cpp_pcx_read_bitmap(const char *name, ubyte *data, ubyte *palette, int path_id);
int cpp_m2v_read_header(const char *name, int *w, int *h, int unused);
int cpp_m2v_read_bitmap(const char *name, ubyte **data, int unused);
const char *cpp_bm_image_error_string(int n);
void cpp_jpeg_write_file(const char *name, ubyte *rgb, int w, int h);

extern "C" {
// ---- The Rust (bitmaps.rs, bitmaps/port.rs) --------------------------------------------------------------------------------
extern unsigned long long rs_bitmaps_counters[BMF_SLOTS];
extern int rs_bitmaps_fault;
void rs_bitmaps_cmd_load_mipmaps();
void rs_bitmaps_cmd_change_texture_res();
int rs_bitmaps_calc_num_pixels(int w, int h, int num_levels);
void rs_bitmaps_read_vbm_header(File *f, const char *name, int *w, int *h, int *format, int *num_frames, int *num_levels, int *fps, int path_id);
void rs_bitmaps_set_mark();
void rs_bitmaps_release_from_mark();
void rs_bitmaps_hash_insert(bitmap_entry *e);
void rs_bitmaps_close();
void rs_bitmaps_free_data(int bm, bool force);
int rs_bitmaps_handle_to_index(int bm);
void rs_bitmaps_set_reduce_textures(bool reduce);
void rs_bitmaps_set_reduced(int bm, bool reduce);
void rs_bitmaps_init();
void rs_bitmaps_free_entry(int index);
int rs_bitmaps_bytes_per_pixel(int format);
int rs_bitmaps_bits_per_pixel(int format);
int rs_bitmaps_get_num_frames(int bm, float *anim_secs);
int rs_bitmaps_get_current_frame(int bm);
int rs_bitmaps_find(const char *name);
int rs_bitmaps_hash_name(const char *name);
int rs_bitmaps_load(const char *name, int path_id, int unk);
int rs_bitmaps_load_internal(const char *name, int path_id, int force_new);
int rs_bitmaps_read_header(const char *name, int *w, int *h, int *format, int *num_levels, int *num_frames, int *fps, int *size, int path_id);
int rs_bitmaps_get_type_from_ext(const char *name);
bitmap_entry *rs_bitmaps_alloc_entry();
bitmap_entry *rs_bitmaps_alloc_entries(int count);
void rs_bitmaps_prefer_vbm(char *name, int *handle, int path_id);
int rs_bitmaps_create_missing(const char *name);
int rs_bitmaps_reload(int bm);
int rs_bitmaps_replace_file(int bm, const char *name, int path_id);
bool rs_bitmaps_is_valid_size(int w, int h);
void rs_bitmaps_get_dimensions(int bm, int *w, int *h);
void rs_bitmaps_get_mipmap_info(int bm, int *w, int *h, int *num_pixels, int *num_levels);
int rs_bitmaps_get_format(int bm);
bool rs_bitmaps_has_alpha(int bm);
int rs_bitmaps_get_data(int bm, void **data, void **palette);
int rs_bitmaps_lock(int bm, ubyte **data, ubyte **palette);
bool rs_bitmaps_lock_tga(int index);
void rs_bitmaps_lock_vbm(File *f, int index);
bool rs_bitmaps_lock_pcx(int index);
bool rs_bitmaps_lock_m2v(int index);
void rs_bitmaps_unlock(int bm);
const char *rs_bitmaps_get_filename(int bm);
void rs_bitmaps_release(int bm);
int rs_bitmaps_create(int format, int w, int h, void *data, void *palette, int a6);
void rs_bitmaps_set_preload_on_load(int on);
int rs_bitmaps_imin(int a, int b);
int rs_bitmaps_tga_rle_encode_row(ubyte *dst, ubyte *src, int dst_bpp, int src_bpp, int row_bytes);
int rs_bitmaps_tga_convert_pixels(ubyte *dst, ubyte *src, int count, int src_bpp, int dst_bpp);
int rs_bitmaps_bytes_equal(const ubyte *a, const ubyte *b, int n);
int rs_bitmaps_tga_read_header(File *f, const char *name, int *w, int *h, int *bpp, int path_id);
int rs_bitmaps_tga_rle_decode(ubyte *dst, ubyte *src, int num_pixels, int pixel_size);
void rs_bitmaps_copy_pixels_advance(int n, ubyte **dst, ubyte **src, int size);
int rs_bitmaps_tga_read_bitmap(File *f, const char *name, ubyte *data, ubyte *palette, int path_id);
int rs_bitmaps_pcx_read_header(File *f, const char *name, int *w, int *h, int *bpp, ubyte *palette, int path_id);
int rs_bitmaps_pcx_read_bitmap(File *f, const char *name, ubyte *data, ubyte *palette, int path_id);
int rs_bitmaps_m2v_read_header(File *f, const char *name, int *w, int *h);
int rs_bitmaps_m2v_read_bitmap(File *f, const char *name, ubyte **data);
const char *rs_bitmaps_image_error_string(int n);
void rs_bitmaps_jpeg_write_file(const char *name, ubyte *rgb, int w, int h);

// ---- The shims (modern/rust_bitmaps.cpp) -------------------------------------------------------------------------------------
int bitmaps_f_open(File *f, const char *name, int mode, int path_id);
int bitmaps_f_close(File *f);
int bitmaps_f_error(File *f);
int bitmaps_f_seek(File *f, int pos, int origin);
int bitmaps_f_size(File *f);
int bitmaps_f_tell(File *f);
int bitmaps_f_read(File *f, void *buf, int len);
int bitmaps_f_read_int(File *f);
short bitmaps_f_read_int16(File *f);
signed char bitmaps_f_read_int8(File *f);
ubyte bitmaps_f_read_uint8(File *f);
int bitmaps_f_path_id(File *f);
int bitmaps_f_exists(const char *name, int path_id);
void *bitmaps_h_new(size_t size);
void bitmaps_h_delete(void *p);
void bitmaps_h_note_delete();
void bitmaps_w_gr_mark_texture_dirty(int bm);
void bitmaps_w_gr_tcache_free(int bm);
void bitmaps_w_gr_page_in(int bm, int flags);
void bitmaps_w_exp_bm_entries_allocated(int index, int count);
void bitmaps_w_exp_bm_loaded(int index, int count, const char *filename, int w, int h, int reduced);
void bitmaps_w_process_command(int types);
void bitmaps_w_print_to_console(const char *s, int flags);
int bitmaps_r_exp_bm_nominal_size(int index, int *w, int *h);
const char *bitmaps_r_names_add(const char *s);
int bitmaps_r_names_get_length();
void bitmaps_r_names_set_length(unsigned int n);
void bitmaps_r_names_reset();
void bitmaps_r_file_change_ext(char *out, const char *name, const char *ext);
void bitmaps_r_error(int unit, int line, const char *msg);
// The frames that own a File and call the Rust's body with it.
void bitmaps_fr_read_vbm_header(const char *name, int *w, int *h, int *format, int *num_frames, int *num_levels, int *fps, int path_id);
void bitmaps_fr_lock_vbm(int index);
int bitmaps_fr_tga_read_header(const char *name, int *w, int *h, int *bpp, int path_id);
int bitmaps_fr_tga_read_bitmap(const char *name, ubyte *data, ubyte *palette, int path_id);
int bitmaps_fr_pcx_read_header(const char *name, int *w, int *h, int *bpp, ubyte *palette, int path_id);
int bitmaps_fr_pcx_read_bitmap(const char *name, ubyte *data, ubyte *palette, int path_id);
int bitmaps_fr_m2v_read_header(const char *name, int *w, int *h);
int bitmaps_fr_m2v_read_bitmap(const char *name, ubyte **data);
}

// ---- The units' calls in the check build --------------------------------------------------------------------------------------
// The windows name these four; without the check they are the plain words.
#if defined(BITMAPS_UNIT) && defined(RUST_BITMAPS_CHECK)
struct bitmaps_file : File {
    int open(const char *name, int mode, int path) { return bitmaps_f_open(this, name, mode, path); }
    int close() { return bitmaps_f_close(this); }
    int error() { return bitmaps_f_error(this); }
    int seek(int pos, int origin) { return bitmaps_f_seek(this, pos, origin); }
    int size(const char *, int) { return bitmaps_f_size(this); }
    int tell() { return bitmaps_f_tell(this); }
    int read(void *buf, int len, int, int) { return bitmaps_f_read(this, buf, len); }
    int read_int(int, int) { return bitmaps_f_read_int(this); }
    short read_int16(int, short) { return bitmaps_f_read_int16(this); }
    char read_int8(int, char) { return bitmaps_f_read_int8(this); }
    ubyte read_uint8(int, ubyte) { return bitmaps_f_read_uint8(this); }
    bool find(const char *name, int path) { return bitmaps_f_exists(name, path) != 0; }
};
struct bitmaps_tag_t { int unused; };
static const bitmaps_tag_t bitmaps_tag = { 0 };
inline void *operator new[](size_t n, const bitmaps_tag_t &) { return bitmaps_h_new(n); }
// bm_free_data's `delete[] (ubyte *)p`: one byte, with a delete of its own that records the pointer.
struct bitmaps_ubyte {
    ubyte v;
    static void operator delete[](void *p) { bitmaps_h_delete(p); }
};
#define BITMAPS_FILE bitmaps_file
#define BITMAPS_NEW new (bitmaps_tag)
#define BITMAPS_DELETE bitmaps_h_note_delete(), delete
#define BITMAPS_UBYTE bitmaps_ubyte
#define gr_mark_texture_dirty(b) bitmaps_w_gr_mark_texture_dirty(b)
#define gr_tcache_free(b) bitmaps_w_gr_tcache_free(b)
#define gr_page_in(b, f) bitmaps_w_gr_page_in(b, f)
#define exp_bm_entries_allocated(i, n) bitmaps_w_exp_bm_entries_allocated(i, n)
#define exp_bm_loaded(i, n, s, w, h, r) bitmaps_w_exp_bm_loaded(i, n, s, w, h, r)
#define process_command(t) bitmaps_w_process_command(t)
#define print_to_console(s, f) bitmaps_w_print_to_console(s, f)
#else
#define BITMAPS_FILE File
#define BITMAPS_NEW new
#define BITMAPS_DELETE delete
#define BITMAPS_UBYTE ubyte
#endif

#endif
