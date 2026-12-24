// The Rust port, round 7 (docs/future/rust-port.md, 2026-12-16): the glue of the module vfile (the virtual files:
// vsdk/unnamed_vfile_0x5128b0.cpp, vsdk/unnamed_vfile_rw_0x525720.cpp, vsdk/unnamed_vfile_array_0x544e50.cpp) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_VFILE. Not original code. Notes: src/rust/notes/vfile.md.
//
// With RUST_VFILE the units' 113 ported functions keep their C++ bodies as the reference (File_vf_cpp /
// FileReader_vf_cpp members under the same names, free functions cpp_<name>: engine/rust/vfile_rust.h). This file
// defines the public names, the shims the Rust calls, and the world layer (vfile_w_*).
//
// --rust: each public name forwards to the Rust export rs_vfile_<name> (src/rust/pathfinding/src/vfile.rs). The world
// shims make their call.
//
// --rust-check: an outermost call (sampled: every call of the pure getters; the first 2,000 calls of every other
// function, then one in 64) runs the C++ FIRST, live: its world calls (the CRT's and Win32's file calls, the packfile
// streams, the progress bar, the FileTrace hooks; the header's macros route the units' calls here) are made and
// recorded with their results and the bytes they read or wrote. Then the state the call can write (the File / the
// FileReader, the four slots, the slot's read buffer, the path table and its string pool, the globals) is set back to
// what it was, and the Rust runs in REPLAY: each of its world calls must be the next recorded one (kind, arguments,
// strings, bytes written) and gets the recorded result and bytes; nothing reaches the world twice and each FileTrace
// hook fires once. The caller's output buffers are given to the Rust as scratch copies (prefilled with their bytes
// before the C++ ran; an input pointer into one is mapped onto the copy). Compared: the result, the state, the
// scratch against the real buffers, and the two call lists. The C++'s end state is written back: the game goes on with
// the C++. Trace-only (the C++ alone): file_init and file_shutdown (atexit, every open file), file_find_files (heap
// nodes), File::read_String_raw and File::read_String (String allocation).
// A call made while a comparison runs goes to the C++ body (the depth guard).
#if defined(RUST_VFILE) && !defined(RUST_VFILE_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <windows.h>
#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include <stddef.h>
#include <io.h>
#include <direct.h>
#include <sys/stat.h>
#include "vsdk/vfile/file.h"
#include "vsdk/vfile/packfile/file_packfile.h"
#include "vsdk/os/vstring.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/os/plainstring.h"
#include "vsdk/os/console.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/quaternion.h"
#include "vsdk/math/matrix.h"
#include "vsdk/bmpman/bmpman.h"
#include "summoner/summoner.h"
#include "engine/rust/vfile_rust.h"
// A slot's read buffer (32 KB) and its caller's buffer go into one snapshot.
#define RG_SNAP_BYTES 0x30000
#define RG_SNAP_RANGES 64
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

// ---- Layouts (vfile.rs mirrors them) -------------------------------------------------------------------------------------
#ifdef _WIN64
static_assert(sizeof(File) == 0x118 && offsetof(File, found) == 4 && offsetof(File, full_path) == 5 &&
                  offsetof(File, packentry) == 0x108 && offsetof(File, _unk10c) == 0x110 && offsetof(File, slot) == 0x114,
              "File layout (vfile.rs File)");
static_assert(sizeof(file_slot) == 0x8050 && offsetof(file_slot, buffer) == 0x2c && offsetof(file_slot, fp) == 0x8030 &&
                  offsetof(file_slot, owner) == 0x8038 && offsetof(file_slot, cipher) == 0x8040,
              "file_slot layout (vfile.rs FileSlot)");
static_assert(sizeof(file_path_entry) == 16, "file_path_entry layout");
static_assert(sizeof(PackfileEntry) == 0x30 && offsetof(PackfileEntry, sector) == 0x10 && offsetof(PackfileEntry, size) == 0x14 &&
                  offsetof(PackfileEntry, packfile) == 0x18,
              "PackfileEntry layout (vfile.rs)");
static_assert(offsetof(Packfile, flags) == 0x20, "Packfile layout (vfile.rs)");
static_assert(sizeof(FileReader) == 0x20 && offsetof(FileReader, file) == 8 && offsetof(FileReader, buffer) == 0x10 &&
                  offsetof(FileReader, pos) == 0x18 && offsetof(FileReader, size) == 0x1c,
              "FileReader layout (vfile.rs)");
static_assert(sizeof(file_find_node) == 0x48 && offsetof(file_find_node, name) == 0x10 &&
                  offsetof(file_find_node, attributes) == 0x38 && offsetof(file_find_node, time) == 0x40,
              "file_find_node layout (vfile.rs FindNode)");
static_assert(sizeof(struct _finddata64i32_t) == 296 && offsetof(struct _finddata64i32_t, time_write) == 24 &&
                  offsetof(struct _finddata64i32_t, size) == 32 && offsetof(struct _finddata64i32_t, name) == 36,
              "_finddata64i32_t layout (vfile.rs FindData)");
static_assert(sizeof(String) == 16 && offsetof(String, buf) == 8, "String layout (vfile.rs VString)");
static_assert(_IONBF == 4, "vfile.rs IONBF");
#endif
static_assert(sizeof(vector3) == 12 && sizeof(quaternion) == 16 && sizeof(matrix) == 36 && sizeof(matrix43) == 48 &&
                  offsetof(matrix, fvec) == 24,
              "math layouts (vfile.rs)");

// ---- The Rust ------------------------------------------------------------------------------------------------------------
enum { VF_COUNT = 113, VF_EVENTS = 6 };
extern "C" {
extern unsigned long long rs_vfile_counters[VF_COUNT + VF_EVENTS];
extern int rs_vfile_fault;
char *rs_vfile_file_get_full_dir(int, char *);
char *rs_vfile_file_make_path(int, const char *, char *);
char *rs_vfile_file_make_cd_path(int, const char *, char *);
bool rs_vfile_file_path_id_valid(int);
void rs_vfile_file_shutdown();
void rs_vfile_file_init(const char *, int);
int rs_vfile_file_add_path(const char *, const char *);
void rs_vfile_file_remove_path(int);
void rs_vfile_file_change_ext(char *, const char *, const char *);
void rs_vfile_file_strip_ext(char *, const char *);
void rs_vfile_file_get_filename(char *, const char *);
char *rs_vfile_file_get_ext(const char *);
int rs_vfile_file_make_path_dirs(int);
int rs_vfile_file_make_dirs(const char *);
void rs_vfile_vfile_raise_access_level();
void rs_vfile_vfile_lower_access_level();
void rs_vfile_file_find_files(file_find_list *, int, const char *, int, void *);
bool rs_vfile_file_exists_on_disk(const char *, int);
bool rs_vfile_file_delete(const char *, int);
void rs_vfile_file_delete_small_files(const char *, int);
bool rs_vfile_file_chdrive(int);
int rs_vfile_file_chdir(const char *);
void rs_vfile_file_set_cd_root(const char *);
void rs_vfile_FileReader_attach_memory(FileReader *, void *, int);
void rs_vfile_FileReader_attach_file(FileReader *, File *);
int rs_vfile_FileReader_tell(FileReader *);
int rs_vfile_FileReader_seek(FileReader *, int, int);
int rs_vfile_FileReader_eof(FileReader *);
int rs_vfile_FileReader_error(FileReader *);
int rs_vfile_FileReader_read(FileReader *, void *, int);
int rs_vfile_FileReader_read_int(FileReader *);
float rs_vfile_FileReader_read_float(FileReader *);
short rs_vfile_FileReader_read_int16(FileReader *);
ushort rs_vfile_FileReader_read_uint16(FileReader *);
char rs_vfile_FileReader_read_int8(FileReader *);
ubyte rs_vfile_FileReader_read_uint8(FileReader *);
void rs_vfile_FileReader_read_vector(FileReader *, vector3 *);
void rs_vfile_FileReader_read_quaternion(FileReader *, quaternion *);
void rs_vfile_FileReader_read_string(FileReader *, char *, int);
bool rs_vfile_File_find_at(File *, const char *, PackfileEntry **, bool);
bool rs_vfile_File_find_in_path(File *, const char *, int, PackfileEntry **, bool);
bool rs_vfile_File_is_absolute_path(File *, const char *);
bool rs_vfile_File_get_packfile_path(File *, char *, int *, int);
int rs_vfile_File_find_free_slot(File *);
int rs_vfile_File_check_flags(File *, int);
bool rs_vfile_File_check_version(File *, int);
int rs_vfile_File_get_version(File *);
void rs_vfile_File_set_version(File *, int);
char *rs_vfile_File_get_full_path(File *);
bool rs_vfile_File_find(File *, const char *, int);
int rs_vfile_File_open_found(File *, int);
int rs_vfile_File_open(File *, const char *, int, int);
int rs_vfile_File_close(File *);
int rs_vfile_File_get_async_status(File *);
int rs_vfile_File_size(File *, const char *, int);
int rs_vfile_File_get_attributes(File *, const char *, int);
int rs_vfile_File_seek(File *, int, int);
int rs_vfile_File_tell(File *);
bool rs_vfile_File_eof(File *);
int rs_vfile_File_error(File *);
bool rs_vfile_File_is_open(File *);
int rs_vfile_File_Delete(File *, const char *, int);
int rs_vfile_File_make_backup(File *, const char *, const char *, int);
void rs_vfile_File_read_String_raw(File *, String *);
bool rs_vfile_File_read_bool(File *, int, bool);
char rs_vfile_File_read_int8(File *, int, char);
ubyte rs_vfile_File_read_uint8(File *, int, ubyte);
short rs_vfile_File_read_int16(File *, int, short);
ushort rs_vfile_File_read_uint16(File *, int, ushort);
int rs_vfile_File_read_int(File *, int, int);
unsigned int rs_vfile_File_read_uint(File *, int, unsigned int);
float rs_vfile_File_read_float(File *, int, float);
void rs_vfile_File_read_vector(File *, vector3 *, int, const vector3 *);
void rs_vfile_File_read_quaternion(File *, quaternion *, int, const quaternion *);
void rs_vfile_File_read_matrix(File *, matrix *, int, const matrix *);
void rs_vfile_File_read_matrix43(File *, matrix43 *, int, const matrix43 *);
void rs_vfile_File_read_String(File *, String *, int, const char *);
void rs_vfile_File_read_string_buf(File *, char *, int, int, const char *);
void rs_vfile_File_read_string(File *, char *, int, int, const char *);
int rs_vfile_File_read_line(File *, char *, int, int);
int rs_vfile_File_read(File *, void *, int, int, int);
void rs_vfile_File_write_bool(File *, unsigned char);
void rs_vfile_File_write_int8(File *, char);
void rs_vfile_File_write_uint8(File *, ubyte);
void rs_vfile_File_write_int16(File *, short);
void rs_vfile_File_write_uint16(File *, ushort);
void rs_vfile_File_write_int(File *, int);
void rs_vfile_File_write_uint(File *, unsigned int);
void rs_vfile_File_write_float(File *, float);
void rs_vfile_File_write_vector(File *, const vector3 *);
void rs_vfile_File_write_quaternion(File *, const quaternion *);
void rs_vfile_File_write_matrix(File *, const matrix *);
void rs_vfile_File_write_matrix43(File *, const matrix43 *);
void rs_vfile_File_write_string(File *, const char *, int);
void rs_vfile_File_write_string_z(File *, const char *);
void rs_vfile_File_write(File *, const void *, int);
void rs_vfile_File_write_line(File *, const char *, int);
void rs_vfile_File_sync_uint8(File *, ubyte *, int, ubyte);
void rs_vfile_File_sync_int16(File *, short *, int, short);
void rs_vfile_File_sync_uint16(File *, ushort *, int, ushort);
void rs_vfile_File_sync_int(File *, int *, int, int);
void rs_vfile_File_sync_uint(File *, unsigned int *, int, unsigned int);
void rs_vfile_File_sync_float(File *, float *, int, float);
void rs_vfile_File_sync_vector(File *, vector3 *, int, const vector3 *);
void rs_vfile_File_sync_quaternion(File *, quaternion *, int, const quaternion *);
void rs_vfile_File_sync_matrix(File *, matrix *, int, const matrix *);
void rs_vfile_File_sync_string_buf(File *, char *, int, int, const char *);
void rs_vfile_File_sync_bytes(File *, void *, int, int);
int rs_vfile_file_read_vector_array(File *, vector3 *, int, int, const vector3 *);
int rs_vfile_file_write_vector_array(File *, const vector3 *, int);
void rs_vfile_file_sync_vector_array(File *, vector3 *, int, int, const vector3 *);
void rs_vfile_file_sync_float_pair_array(File *, vector2 *, int, int, const vector2 *);
int rs_vfile_file_read_int16_array(File *, short *, int);
int rs_vfile_file_write_int16_array(File *, const short *, int);
void rs_vfile_file_sync_int16_array(File *, short *, int);
}

// ---- The module ----------------------------------------------------------------------------------------------------------
enum {
    F_get_full_dir, F_make_path, F_make_cd_path, F_path_id_valid, F_shutdown, F_init, F_add_path, F_remove_path,
    F_change_ext, F_strip_ext, F_get_filename, F_get_ext, F_make_path_dirs, F_make_dirs, F_raise, F_lower, F_find_files,
    F_exists_on_disk, F_delete, F_chdrive, F_chdir, F_set_cd_root,
    F_fr_attach_memory, F_fr_attach_file, F_fr_tell, F_fr_seek, F_fr_eof, F_fr_error, F_fr_read, F_fr_read_int,
    F_fr_read_float, F_fr_read_int16, F_fr_read_uint16, F_fr_read_int8, F_fr_read_uint8, F_fr_read_vector,
    F_fr_read_quaternion, F_fr_read_string,
    F_find_at, F_find_in_path, F_is_absolute_path, F_get_packfile_path, F_find_free_slot, F_check_flags, F_check_version,
    F_get_version, F_set_version, F_get_full_path, F_find, F_open_found, F_open, F_close, F_get_async_status, F_size,
    F_seek, F_tell, F_eof, F_error, F_is_open, F_Delete, F_make_backup,
    F_read_String_raw, F_read_bool, F_read_int8, F_read_uint8, F_read_int16, F_read_uint16, F_read_int, F_read_uint,
    F_read_float, F_read_vector, F_read_quaternion, F_read_matrix, F_read_matrix43, F_read_String, F_read_string_buf,
    F_read_string, F_read_line, F_read,
    F_write_bool, F_write_int8, F_write_uint8, F_write_int16, F_write_uint16, F_write_int, F_write_uint, F_write_float,
    F_write_vector, F_write_quaternion, F_write_matrix, F_write_matrix43, F_write_string, F_write_string_z, F_write,
    F_write_line,
    F_sync_uint8, F_sync_int16, F_sync_uint16, F_sync_int, F_sync_uint, F_sync_float, F_sync_vector, F_sync_quaternion,
    F_sync_matrix, F_sync_string_buf, F_sync_bytes,
    F_read_vector_array, F_write_vector_array, F_sync_vector_array, F_sync_float_pair_array, F_read_int16_array,
    F_write_int16_array, F_sync_int16_array,
    F_COUNT
};
static_assert(F_COUNT == VF_COUNT, "vfile function count (vfile.rs F_COUNT)");
static const char *const fn_names[F_COUNT] = {
    "file_get_full_dir", "file_make_path", "file_make_cd_path", "file_path_id_valid", "file_shutdown", "file_init",
    "file_add_path", "file_remove_path", "file_change_ext", "file_strip_ext", "file_get_filename", "file_get_ext",
    "file_make_path_dirs", "file_make_dirs", "vfile_raise_access_level", "vfile_lower_access_level", "file_find_files",
    "file_exists_on_disk", "file_delete", "file_chdrive", "file_chdir", "file_set_cd_root",
    "FileReader_attach_memory", "FileReader_attach_file", "FileReader_tell", "FileReader_seek", "FileReader_eof",
    "FileReader_error", "FileReader_read", "FileReader_read_int", "FileReader_read_float", "FileReader_read_int16",
    "FileReader_read_uint16", "FileReader_read_int8", "FileReader_read_uint8", "FileReader_read_vector",
    "FileReader_read_quaternion", "FileReader_read_string",
    "find_at", "find_in_path", "is_absolute_path", "get_packfile_path", "find_free_slot", "check_flags", "check_version",
    "get_version", "set_version", "get_full_path", "find", "open_found", "open", "close", "get_async_status", "size",
    "seek", "tell", "eof", "error", "is_open", "Delete", "make_backup",
    "read_String_raw", "read_bool", "read_int8", "read_uint8", "read_int16", "read_uint16", "read_int", "read_uint",
    "read_float", "read_vector", "read_quaternion", "read_matrix", "read_matrix43", "read_String", "read_string_buf",
    "read_string", "read_line", "read",
    "write_bool", "write_int8", "write_uint8", "write_int16", "write_uint16", "write_int", "write_uint", "write_float",
    "write_vector", "write_quaternion", "write_matrix", "write_matrix43", "write_string", "write_string_z", "write",
    "write_line",
    "sync_uint8", "sync_int16", "sync_uint16", "sync_int", "sync_uint", "sync_float", "sync_vector", "sync_quaternion",
    "sync_matrix", "sync_string_buf", "sync_bytes",
    "file_read_vector_array", "file_write_vector_array", "file_sync_vector_array", "file_sync_float_pair_array",
    "file_read_int16_array", "file_write_int16_array", "file_sync_int16_array",
};
static unsigned char fn_checked[F_COUNT];
RG_COUNTERS(F_COUNT);
RG_MODULE(M, "vfile", F_COUNT, fn_names, rs_vfile_counters, fn_checked);
static unsigned long long sampled_out, skipped_large, world_mismatch;

static struct vf_init {
    vf_init()
    {
        for (int f = 0; f < F_COUNT; f++)
            fn_checked[f] = 1;
        fn_checked[F_init] = fn_checked[F_shutdown] = fn_checked[F_find_files] = fn_checked[F_read_String_raw] =
            fn_checked[F_read_String] = 0;
#ifdef RUST_VFILE_FAULT
        rs_vfile_fault = 1;   // the planted read fault (notes, "The planted fault"); never in a normal build
#endif
    }
} vf_init_once;

// For the difftest (src/rust/pathfinding/src/vfile/difftest.cpp).
extern "C" const char *rust_vfile_function_name(int f) { return f >= 0 && f < F_COUNT ? fn_names[f] : "?"; }
extern "C" void rust_vfile_function_counts(int f, unsigned long long *checks, unsigned long long *diffs,
                                           unsigned long long *cpp, unsigned long long *rs)
{
    *checks = fn_checks[f];
    *diffs = fn_diffs[f];
    *cpp = cpp_calls[f];
    *rs = rs_vfile_counters[f];
}
extern "C" unsigned long long rust_vfile_event(int e) { return e >= 0 && e < VF_EVENTS ? rs_vfile_counters[VF_COUNT + e] : 0; }

#ifdef FIXED_BUILD
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_VFILE_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static void report(const char *when)
{
    const unsigned long long *e = rs_vfile_counters + VF_COUNT;
    char extra[400];
    snprintf(extra, sizeof extra,
             "; events: add_path ext long %llu, find ext long %llu, find_files name long %llu, backup path long %llu,"
             " last ext long %llu; planted fault fired %llu; sampled out %llu, skipped (large) %llu, world call mismatches %llu",
             e[0], e[1], e[2], e[3], e[4], e[5], sampled_out, skipped_large, world_mismatch);
    rg_report(&M, &fmt, check, when, extra);
}
static void report_at_exit() { report("at exit"); }
void rust_vfile_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust vfile: %s%s", check ? "check mode (--rust-check)" : "--rust", rs_vfile_fault ? "; PLANTED READ FAULT" : "");
    if (r == 2)
        report("5 s");
}
void rust_vfile_level_loaded() {}
#endif

extern StringPool file_string_pool;   // the unit's path pool (not in a header)

// ---- The shims: the Rust's way to the C++ outside the units (not the world) -----------------------------------------------
extern "C" {
#ifndef RUST_VFILE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
char *vfile_stristr(const char *s, const char *t) { return stristr(s, t); }
char *vfile_strlwr(char *s) { return strlwr(s); }
char *vfile_pool_add(const char *s) { return file_string_pool.Add(s); }
char *vfile_pool_add_unique(const char *s) { return (char *)file_string_pool.AddUnique(s); }
PackfileEntry *vfile_packfile_find(const char *path) { return packfile_find(path); }
void vfile_packfile_init() { packfile_init(); }
void vfile_packfile_release_string_pool() { packfile_release_string_pool(); }
void vfile_cipher_crypt(lfsr_cipher *c, void *buf, int len) { c->crypt(buf, len); }
void vfile_cipher_get_key(lfsr_cipher *c, unsigned int *key) { c->get_key(key); }
void vfile_cipher_set_key(lfsr_cipher *c, const unsigned int *key) { c->set_key(key); }
void vfile_string_free(String *s) { s->free(); }
void vfile_string_alloc(String *s, int len) { s->alloc(len); }
#endif
void vfile_string_assign(String *s, const char *cstr) { *s = cstr; }
void vfile_init_defaults()
{
    file_zero_vector.zero();
    file_identity_quaternion.make_identity();
    file_default_matrix.make_identity();
}
void vfile_atexit_shutdown() { atexit(file_shutdown); }
#ifndef RUST_VFILE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
file_find_node *vfile_new_find_node() { return new file_find_node; }
#endif
}

// ---- The world layer ----------------------------------------------------------------------------------------------------
// PASS: make the call. RECORD (the C++ side of a comparison): make it with the layer off (calls made inside it are
// not recorded) and record it. REPLAY (the Rust side): compare with the next recorded call, return its result.
enum { W_PASS, W_RECORD, W_REPLAY };
static int w_mode = W_PASS;
enum {
    K_FOPEN = 1, K_FCLOSE, K_FREAD, K_FWRITE, K_FSEEK, K_SETVBUF, K_FILENO, K_FILELENGTH, K_STAT, K_FINDFIRST, K_FINDNEXT,
    K_FINDCLOSE, K_MKDIR, K_UNLINK, K_RENAME, K_SETATTR, K_GETATTR, K_GETDRIVE, K_CHDRIVE, K_CHDIR, K_MODNAME, K_SHORTPATH,
    K_PF_FOPEN, K_PF_FCLOSE, K_PF_FREAD, K_PF_FSEEK, K_PF_FSTATUS, K_PROGRESS, K_FT_OPEN, K_FT_CLOSE, K_FT_WRITE
};
static const char *const k_names[] = { "?", "fopen", "fclose", "fread", "fwrite", "fseek", "setvbuf", "fileno",
                                       "filelength", "stat", "findfirst", "findnext", "findclose", "mkdir", "unlink",
                                       "rename", "setattr", "getattr", "getdrive", "chdrive", "chdir", "modname",
                                       "shortpath", "pf_fopen", "pf_fclose", "pf_fread", "pf_fseek", "pf_fstatus",
                                       "progress", "ft_open", "ft_close", "ft_write" };
struct w_call {
    int kind;
    long long a[3];       // integer / handle arguments (pointers to data are not compared, their bytes are)
    long long result;
    size_t sp, sn;        // the string arguments ("a\0b\0") in w_str
    size_t dp, dn;        // bytes: read by the call (fread, findfirst, ...) or written (fwrite, ft_write)
};
static w_call *w_calls;
static size_t w_ncalls, w_capcalls, w_next;
static unsigned char *w_bytes;
static size_t w_nbytes, w_capbytes;
static rg_check *w_chk;
static bool w_bad;

static size_t w_put(const void *p, size_t n)
{
    if (w_nbytes + n > w_capbytes) {
        size_t c = w_capbytes ? w_capbytes : 1 << 16;
        while (c < w_nbytes + n)
            c *= 2;
        w_bytes = (unsigned char *)realloc(w_bytes, c);
        w_capbytes = c;
    }
    if (n)
        memcpy(w_bytes + w_nbytes, p, n);
    w_nbytes += n;
    return w_nbytes - n;
}
static size_t w_put_strs(const char *s1, const char *s2, size_t *len)
{
    size_t start = w_nbytes;
    if (s1)
        w_put(s1, strlen(s1) + 1);
    else
        w_put("\x01", 2);
    if (s2)
        w_put(s2, strlen(s2) + 1);
    *len = w_nbytes - start;
    return start;
}
static void w_rec(int kind, long long a0, long long a1, long long a2, long long result, const char *s1, const char *s2,
                  const void *data, size_t dn)
{
    if (w_ncalls == w_capcalls) {
        w_capcalls = w_capcalls ? w_capcalls * 2 : 256;
        w_calls = (w_call *)realloc(w_calls, w_capcalls * sizeof(w_call));
    }
    w_call &c = w_calls[w_ncalls++];
    c.kind = kind;
    c.a[0] = a0;
    c.a[1] = a1;
    c.a[2] = a2;
    c.result = result;
    c.sp = w_put_strs(s1, s2, &c.sn);
    c.dn = dn;
    c.dp = w_put(data, dn);
}
static void w_note(const char *fmt, ...)
{
    if (!w_chk || w_bad)
        return;
    w_bad = true;
    world_mismatch++;
    char t[300];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(t, sizeof t, fmt, ap);
    va_end(ap);
    rg_note(w_chk, " world call #%u: %s;", (unsigned)w_next, t);
}
// The next recorded call, if it is this one (kind, arguments, strings; `data` the bytes written, compared); else NULL.
static const w_call *w_match(int kind, long long a0, long long a1, long long a2, const char *s1, const char *s2,
                             const void *data, size_t dn)
{
    if (w_next >= w_ncalls) {
        w_note("rs %s, cpp made no more calls", k_names[kind]);
        return NULL;
    }
    const w_call &c = w_calls[w_next];
    if (c.kind != kind) {
        w_note("rs %s cpp %s", k_names[kind], k_names[c.kind]);
        w_next++;
        return NULL;
    }
    size_t sn;
    size_t sp = w_put_strs(s1, s2, &sn);
    bool same_s = sn == c.sn && !memcmp(w_bytes + sp, w_bytes + c.sp, sn);
    w_nbytes = sp;   // the probe is not kept
    if (c.a[0] != a0 || c.a[1] != a1 || c.a[2] != a2 || !same_s)
        w_note("%s arguments rs %lld,%lld,%lld '%s' cpp %lld,%lld,%lld '%s'", k_names[kind], a0, a1, a2, s1 ? s1 : "(null)",
               c.a[0], c.a[1], c.a[2], (const char *)(w_bytes + c.sp));
    else if (data && (dn != c.dn || memcmp(data, w_bytes + c.dp, dn)))
        w_note("%s bytes differ (rs %u, cpp %u bytes)", k_names[kind], (unsigned)dn, (unsigned)c.dn);
    w_next++;
    return &c;
}
#define W_RECORDING(call)                                                                                              \
    do {                                                                                                               \
        w_mode = W_PASS;                                                                                               \
        call;                                                                                                          \
        w_mode = W_RECORD;                                                                                             \
    } while (0)
// The handle of a FILE * in the lists (the same stream on both sides).
#define H(fp) ((long long)(intptr_t)(fp))

extern "C" {
FILE *vfile_w_fopen(const char *path, const char *mode)
{
    if (w_mode == W_PASS)
        return fopen(path, mode);
    if (w_mode == W_RECORD) {
        FILE *r;
        W_RECORDING(r = fopen(path, mode));
        w_rec(K_FOPEN, 0, 0, 0, H(r), path, mode, NULL, 0);
        return r;
    }
    const w_call *c = w_match(K_FOPEN, 0, 0, 0, path, mode, NULL, 0);
    return c ? (FILE *)(intptr_t)c->result : NULL;
}
int vfile_w_fclose(FILE *fp)
{
    if (w_mode == W_PASS)
        return fclose(fp);
    if (w_mode == W_RECORD) {
        int r;
        W_RECORDING(r = fclose(fp));
        w_rec(K_FCLOSE, H(fp), 0, 0, r, NULL, NULL, NULL, 0);
        return r;
    }
    const w_call *c = w_match(K_FCLOSE, H(fp), 0, 0, NULL, NULL, NULL, 0);
    return c ? (int)c->result : -1;
}
size_t vfile_w_fread(void *buf, size_t size, size_t n, FILE *fp)
{
    if (w_mode == W_PASS)
        return fread(buf, size, n, fp);
    if (w_mode == W_RECORD) {
        size_t r;
        W_RECORDING(r = fread(buf, size, n, fp));
        w_rec(K_FREAD, (long long)size, (long long)n, H(fp), (long long)r, NULL, NULL, buf, r * size);
        return r;
    }
    const w_call *c = w_match(K_FREAD, (long long)size, (long long)n, H(fp), NULL, NULL, NULL, 0);
    if (!c)
        return 0;
    memcpy(buf, w_bytes + c->dp, c->dn);
    return (size_t)c->result;
}
size_t vfile_w_fwrite(const void *buf, size_t size, size_t n, FILE *fp)
{
    if (w_mode == W_PASS)
        return fwrite(buf, size, n, fp);
    if (w_mode == W_RECORD) {
        size_t r;
        W_RECORDING(r = fwrite(buf, size, n, fp));
        w_rec(K_FWRITE, (long long)size, (long long)n, H(fp), (long long)r, NULL, NULL, buf, size * n);
        return r;
    }
    const w_call *c = w_match(K_FWRITE, (long long)size, (long long)n, H(fp), NULL, NULL, buf, size * n);
    return c ? (size_t)c->result : 0;
}
int vfile_w_fseek(FILE *fp, long off, int origin)
{
    if (w_mode == W_PASS)
        return fseek(fp, off, origin);
    if (w_mode == W_RECORD) {
        int r;
        W_RECORDING(r = fseek(fp, off, origin));
        w_rec(K_FSEEK, H(fp), off, origin, r, NULL, NULL, NULL, 0);
        return r;
    }
    const w_call *c = w_match(K_FSEEK, H(fp), off, origin, NULL, NULL, NULL, 0);
    return c ? (int)c->result : -1;
}
int vfile_w_setvbuf(FILE *fp, char *buf, int mode, size_t size)
{
    if (w_mode == W_PASS)
        return setvbuf(fp, buf, mode, size);
    if (w_mode == W_RECORD) {
        int r;
        W_RECORDING(r = setvbuf(fp, buf, mode, size));
        w_rec(K_SETVBUF, H(fp), mode, (long long)size + (buf ? 1LL << 40 : 0), r, NULL, NULL, NULL, 0);
        return r;
    }
    const w_call *c = w_match(K_SETVBUF, H(fp), mode, (long long)size + (buf ? 1LL << 40 : 0), NULL, NULL, NULL, 0);
    return c ? (int)c->result : -1;
}
int vfile_w_fileno(FILE *fp)
{
    if (w_mode == W_PASS)
        return _fileno(fp);
    if (w_mode == W_RECORD) {
        int r;
        W_RECORDING(r = _fileno(fp));
        w_rec(K_FILENO, H(fp), 0, 0, r, NULL, NULL, NULL, 0);
        return r;
    }
    const w_call *c = w_match(K_FILENO, H(fp), 0, 0, NULL, NULL, NULL, 0);
    return c ? (int)c->result : -1;
}
long vfile_w_filelength(int fd)
{
    if (w_mode == W_PASS)
        return _filelength(fd);
    if (w_mode == W_RECORD) {
        long r;
        W_RECORDING(r = _filelength(fd));
        w_rec(K_FILELENGTH, fd, 0, 0, r, NULL, NULL, NULL, 0);
        return r;
    }
    const w_call *c = w_match(K_FILELENGTH, fd, 0, 0, NULL, NULL, NULL, 0);
    return c ? (long)c->result : -1;
}
// The Rust passes no buffer (it reads only the result); the C++ gets its struct filled in both other modes.
int vfile_w_stat(const char *path, void *st)
{
    struct _stat64i32 local;
    struct _stat64i32 *s = st ? (struct _stat64i32 *)st : &local;
    if (w_mode == W_PASS)
        return _stat64i32(path, s);
    if (w_mode == W_RECORD) {
        int r;
        W_RECORDING(r = _stat64i32(path, s));
        w_rec(K_STAT, 0, 0, 0, r, path, NULL, NULL, 0);
        return r;
    }
    const w_call *c = w_match(K_STAT, 0, 0, 0, path, NULL, NULL, 0);
    return c ? (int)c->result : -1;
}
intptr_t vfile_w_findfirst(const char *pattern, void *fd)
{
    if (w_mode == W_PASS)
        return _findfirst64i32(pattern, (struct _finddata64i32_t *)fd);
    if (w_mode == W_RECORD) {
        intptr_t r;
        W_RECORDING(r = _findfirst64i32(pattern, (struct _finddata64i32_t *)fd));
        w_rec(K_FINDFIRST, 0, 0, 0, r, pattern, NULL, fd, sizeof(struct _finddata64i32_t));
        return r;
    }
    const w_call *c = w_match(K_FINDFIRST, 0, 0, 0, pattern, NULL, NULL, 0);
    if (!c)
        return -1;
    memcpy(fd, w_bytes + c->dp, c->dn);
    return (intptr_t)c->result;
}
int vfile_w_findnext(intptr_t h, void *fd)
{
    if (w_mode == W_PASS)
        return _findnext64i32(h, (struct _finddata64i32_t *)fd);
    if (w_mode == W_RECORD) {
        int r;
        W_RECORDING(r = _findnext64i32(h, (struct _finddata64i32_t *)fd));
        w_rec(K_FINDNEXT, h, 0, 0, r, NULL, NULL, fd, sizeof(struct _finddata64i32_t));
        return r;
    }
    const w_call *c = w_match(K_FINDNEXT, h, 0, 0, NULL, NULL, NULL, 0);
    if (!c)
        return -1;
    memcpy(fd, w_bytes + c->dp, c->dn);
    return (int)c->result;
}
int vfile_w_findclose(intptr_t h)
{
    if (w_mode == W_PASS)
        return _findclose(h);
    if (w_mode == W_RECORD) {
        int r;
        W_RECORDING(r = _findclose(h));
        w_rec(K_FINDCLOSE, h, 0, 0, r, NULL, NULL, NULL, 0);
        return r;
    }
    const w_call *c = w_match(K_FINDCLOSE, h, 0, 0, NULL, NULL, NULL, 0);
    return c ? (int)c->result : -1;
}
#define W_STR1(K, expr, path, fail)                                                                                     \
    {                                                                                                                  \
        if (w_mode == W_PASS)                                                                                          \
            return expr;                                                                                               \
        if (w_mode == W_RECORD) {                                                                                      \
            long long r;                                                                                               \
            W_RECORDING(r = (long long)(expr));                                                                        \
            w_rec(K, 0, 0, 0, r, path, NULL, NULL, 0);                                                                 \
            return r;                                                                                                  \
        }                                                                                                              \
        const w_call *c = w_match(K, 0, 0, 0, path, NULL, NULL, 0);                                                     \
        return c ? c->result : (fail);                                                                                 \
    }
int vfile_w_mkdir(const char *path) W_STR1(K_MKDIR, _mkdir(path), path, -1)
int vfile_w_unlink(const char *path) W_STR1(K_UNLINK, _unlink(path), path, -1)
int vfile_w_chdir(const char *path) W_STR1(K_CHDIR, _chdir(path), path, -1)
unsigned int vfile_w_get_attributes(const char *path) W_STR1(K_GETATTR, GetFileAttributesA(path), path, 0xffffffffu)
int vfile_w_rename(const char *from, const char *to)
{
    if (w_mode == W_PASS)
        return rename(from, to);
    if (w_mode == W_RECORD) {
        int r;
        W_RECORDING(r = rename(from, to));
        w_rec(K_RENAME, 0, 0, 0, r, from, to, NULL, 0);
        return r;
    }
    const w_call *c = w_match(K_RENAME, 0, 0, 0, from, to, NULL, 0);
    return c ? (int)c->result : -1;
}
int vfile_w_set_attributes(const char *path, unsigned int a)
{
    if (w_mode == W_PASS)
        return SetFileAttributesA(path, a);
    if (w_mode == W_RECORD) {
        int r;
        W_RECORDING(r = SetFileAttributesA(path, a));
        w_rec(K_SETATTR, a, 0, 0, r, path, NULL, NULL, 0);
        return r;
    }
    const w_call *c = w_match(K_SETATTR, a, 0, 0, path, NULL, NULL, 0);
    return c ? (int)c->result : 0;
}
#define W_INT(K, expr, a0, fail)                                                                                        \
    {                                                                                                                  \
        if (w_mode == W_PASS)                                                                                          \
            return expr;                                                                                               \
        if (w_mode == W_RECORD) {                                                                                      \
            long long r;                                                                                               \
            W_RECORDING(r = (long long)(expr));                                                                        \
            w_rec(K, a0, 0, 0, r, NULL, NULL, NULL, 0);                                                                \
            return r;                                                                                                  \
        }                                                                                                              \
        const w_call *c = w_match(K, a0, 0, 0, NULL, NULL, NULL, 0);                                                    \
        return c ? c->result : (fail);                                                                                 \
    }
int vfile_w_getdrive() W_INT(K_GETDRIVE, _getdrive(), 0, 0)
int vfile_w_chdrive(int drive) W_INT(K_CHDRIVE, _chdrive(drive), drive, -1)
#ifndef RUST_VFILE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int vfile_w_packfile_fopen(PackfileEntry *e) W_INT(K_PF_FOPEN, packfile_fopen(e), H(e), 0)
int vfile_w_packfile_fstatus(PackfileEntry *e) W_INT(K_PF_FSTATUS, packfile_fstatus(e), H(e), 1)
#endif
int vfile_w_progress_update(int flags) W_INT(K_PROGRESS, progress_update(flags), flags, 0)
int vfile_w_packfile_fclose(PackfileEntry *e)
{
    if (w_mode == W_PASS) {
        packfile_fclose(e);
        return 0;
    }
    if (w_mode == W_RECORD) {
        W_RECORDING(packfile_fclose(e));
        w_rec(K_PF_FCLOSE, H(e), 0, 0, 0, NULL, NULL, NULL, 0);
        return 0;
    }
    w_match(K_PF_FCLOSE, H(e), 0, 0, NULL, NULL, NULL, 0);
    return 0;
}
#ifndef RUST_VFILE_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int vfile_w_packfile_fseek(PackfileEntry *e, int off, int origin)
{
    if (w_mode == W_PASS)
        return packfile_fseek(e, off, origin);
    if (w_mode == W_RECORD) {
        int r;
        W_RECORDING(r = packfile_fseek(e, off, origin));
        w_rec(K_PF_FSEEK, H(e), off, origin, r, NULL, NULL, NULL, 0);
        return r;
    }
    const w_call *c = w_match(K_PF_FSEEK, H(e), off, origin, NULL, NULL, NULL, 0);
    return c ? (int)c->result : 0;
}
int vfile_w_packfile_fread(void *buf, int size, int n, PackfileEntry *e, int unused)
{
    if (w_mode == W_PASS)
        return packfile_fread(buf, size, n, e, unused);
    if (w_mode == W_RECORD) {
        int r;
        W_RECORDING(r = packfile_fread(buf, size, n, e, unused));
        w_rec(K_PF_FREAD, ((long long)size << 32) | (unsigned)n, H(e), unused, r, NULL, NULL, buf,
              r > 0 && size > 0 ? (size_t)r * size : 0);
        return r;
    }
    const w_call *c = w_match(K_PF_FREAD, ((long long)size << 32) | (unsigned)n, H(e), unused, NULL, NULL, NULL, 0);
    if (!c)
        return 0;
    memcpy(buf, w_bytes + c->dp, c->dn);
    return (int)c->result;
}
#endif
unsigned int vfile_w_get_module_file_name(char *buf, unsigned int size)
{
    return GetModuleFileNameA(NULL, buf, size);   // file_init only (trace-only): never in a comparison
}
unsigned int vfile_w_get_short_path_name(const char *path, char *buf, unsigned int size)
{
    return GetShortPathNameA(path, buf, size);    // file_init only
}
}
// The FileTrace hooks (modern/file_trace.cpp): each fires once per real call, from whichever side made it.
void modern_ft_file_open(int, const char *);
void modern_ft_file_close(int);
void modern_ft_file_write(int, const void *, int);
extern "C" {
void vfile_w_ft_open(int slot, const char *path)
{
    if (w_mode == W_PASS) {
        modern_ft_file_open(slot, path);
        return;
    }
    if (w_mode == W_RECORD) {
        W_RECORDING(modern_ft_file_open(slot, path));
        w_rec(K_FT_OPEN, slot, 0, 0, 0, path, NULL, NULL, 0);
        return;
    }
    w_match(K_FT_OPEN, slot, 0, 0, path, NULL, NULL, 0);
}
void vfile_w_ft_close(int slot)
{
    if (w_mode == W_PASS) {
        modern_ft_file_close(slot);
        return;
    }
    if (w_mode == W_RECORD) {
        W_RECORDING(modern_ft_file_close(slot));
        w_rec(K_FT_CLOSE, slot, 0, 0, 0, NULL, NULL, NULL, 0);
        return;
    }
    w_match(K_FT_CLOSE, slot, 0, 0, NULL, NULL, NULL, 0);
}
void vfile_w_ft_write(int slot, const void *buf, int len)
{
    if (w_mode == W_PASS) {
        modern_ft_file_write(slot, buf, len);
        return;
    }
    if (w_mode == W_RECORD) {
        W_RECORDING(modern_ft_file_write(slot, buf, len));
        w_rec(K_FT_WRITE, slot, len, 0, 0, NULL, NULL, buf, len > 0 ? (size_t)len : 0);
        return;
    }
    w_match(K_FT_WRITE, slot, len, 0, NULL, NULL, buf, len > 0 ? (size_t)len : 0);
}
}

// ---- The not-ported members (scope ledger): the C++ alone in every build ------------------------------------------------
#define FC(p) RG_CPP_REF(File_vf_cpp, p)
#define FRC(p) RG_CPP_REF(FileReader_vf_cpp, p)
#ifdef RUST_VFILE_RETIRED   // link-build --retire vfile (round 15): the two of them live code still calls are Rust; the rest have no caller
int File::get_attributes(const char *name, int path_id) { return rs_vfile_File_get_attributes(this, name, path_id); }
void file_delete_small_files(const char *pattern, int path_id) { rs_vfile_file_delete_small_files(pattern, path_id); }
#else
bool File::find_on_cd(const char *name, int path_id, bool use_packfiles) { return FC(this)->find_on_cd(name, path_id, use_packfiles); }
char *File::get_filename() { return FC(this)->get_filename(); }
void File::set_cipher_key(unsigned int key) { FC(this)->set_cipher_key(key); }
int File::check_stream_error() { return FC(this)->check_stream_error(); }
bool File::is_in_packfile() { return FC(this)->is_in_packfile(); }
int File::get_path_id() { return FC(this)->get_path_id(); }
int File::get_attributes(const char *name, int path_id) { return FC(this)->get_attributes(name, path_id); }
int File::set_attributes(int flags, const char *name, int path_id) { return FC(this)->set_attributes(flags, name, path_id); }
int File::clear_attributes(int flags, const char *name, int path_id) { return FC(this)->clear_attributes(flags, name, path_id); }
int File::calc_crc32(unsigned int *crc, const char *name, int path_id) { return FC(this)->calc_crc32(crc, name, path_id); }
void File::read_String8(String *s, int min_ver, const char *def) { FC(this)->read_String8(s, min_ver, def); }
int File::read_line_String(String *s, int min_ver) { return FC(this)->read_line_String(s, min_ver); }
void File::sync_bool(bool *v, int min_ver, bool def) { FC(this)->sync_bool(v, min_ver, def); }
void File::sync_int8(char *v, int min_ver, char def) { FC(this)->sync_int8(v, min_ver, def); }
void File::sync_matrix43(matrix43 *m, int min_ver, const matrix43 *def) { FC(this)->sync_matrix43(m, min_ver, def); }
void File::sync_String(String *s, int min_ver, const char *def) { FC(this)->sync_String(s, min_ver, def); }
#endif // RUST_VFILE_RETIRED

#ifndef RUST_VFILE_CHECK

// ==== --rust: the public names forward to the Rust ===========================================================================

char *file_get_full_dir(int id, char *out) { return rs_vfile_file_get_full_dir(id, out); }
char *file_make_path(int id, const char *name, char *out) { return rs_vfile_file_make_path(id, name, out); }
char *file_make_cd_path(int id, const char *name, char *out) { return rs_vfile_file_make_cd_path(id, name, out); }
bool file_path_id_valid(int id) { return rs_vfile_file_path_id_valid(id); }
void file_shutdown() { rs_vfile_file_shutdown(); }
void file_init(const char *path, int use_packfiles) { rs_vfile_file_init(path, use_packfiles); }
int file_add_path(const char *dir, const char *exts) { return rs_vfile_file_add_path(dir, exts); }
void file_remove_path(int id) { rs_vfile_file_remove_path(id); }
void file_change_ext(char *out, const char *name, const char *ext) { rs_vfile_file_change_ext(out, name, ext); }
void file_strip_ext(char *out, const char *name) { rs_vfile_file_strip_ext(out, name); }
void file_get_filename(char *out, const char *path) { rs_vfile_file_get_filename(out, path); }
char *file_get_ext(const char *name) { return rs_vfile_file_get_ext(name); }
int file_make_path_dirs(int id) { return rs_vfile_file_make_path_dirs(id); }
int file_make_dirs(const char *path) { return rs_vfile_file_make_dirs(path); }
void vfile_raise_access_level() { rs_vfile_vfile_raise_access_level(); }
void vfile_lower_access_level() { rs_vfile_vfile_lower_access_level(); }
void file_find_files(file_find_list *l, int id, const char *pat, int flags, void *cb) { rs_vfile_file_find_files(l, id, pat, flags, cb); }
bool file_exists_on_disk(const char *name, int id) { return rs_vfile_file_exists_on_disk(name, id); }
bool file_delete(const char *name, int id) { return rs_vfile_file_delete(name, id); }
bool file_chdrive(int d) { return rs_vfile_file_chdrive(d); }
int file_chdir(const char *path) { return rs_vfile_file_chdir(path); }
void file_set_cd_root(const char *path) { rs_vfile_file_set_cd_root(path); }

void FileReader::attach_memory(void *buf, int size) { rs_vfile_FileReader_attach_memory(this, buf, size); }
void FileReader::attach_file(File *f) { rs_vfile_FileReader_attach_file(this, f); }
int FileReader::tell() { return rs_vfile_FileReader_tell(this); }
int FileReader::seek(int offset, int origin) { return rs_vfile_FileReader_seek(this, offset, origin); }
int FileReader::eof() { return rs_vfile_FileReader_eof(this); }
int FileReader::error() { return rs_vfile_FileReader_error(this); }
int FileReader::read(void *buf, int len) { return rs_vfile_FileReader_read(this, buf, len); }
int FileReader::read_int() { return rs_vfile_FileReader_read_int(this); }
float FileReader::read_float() { return rs_vfile_FileReader_read_float(this); }
short FileReader::read_int16() { return rs_vfile_FileReader_read_int16(this); }
ushort FileReader::read_uint16() { return rs_vfile_FileReader_read_uint16(this); }
char FileReader::read_int8() { return rs_vfile_FileReader_read_int8(this); }
ubyte FileReader::read_uint8() { return rs_vfile_FileReader_read_uint8(this); }
void FileReader::read_vector(vector3 *out) { rs_vfile_FileReader_read_vector(this, out); }
void FileReader::read_quaternion(quaternion *out) { rs_vfile_FileReader_read_quaternion(this, out); }
void FileReader::read_string(char *buf, int max) { rs_vfile_FileReader_read_string(this, buf, max); }

bool File::find_at(const char *path, PackfileEntry **entry, bool up) { return rs_vfile_File_find_at(this, path, entry, up); }
bool File::find_in_path(const char *name, int id, PackfileEntry **entry, bool up) { return rs_vfile_File_find_in_path(this, name, id, entry, up); }
bool File::is_absolute_path(const char *name) { return rs_vfile_File_is_absolute_path(this, name); }
bool File::get_packfile_path(char *out, int *offset, int max) { return rs_vfile_File_get_packfile_path(this, out, offset, max); }
int File::find_free_slot() { return rs_vfile_File_find_free_slot(this); }
int File::check_flags(int mask) { return rs_vfile_File_check_flags(this, mask); }
bool File::check_version(int min_ver) { return rs_vfile_File_check_version(this, min_ver); }
int File::get_version() { return rs_vfile_File_get_version(this); }
void File::set_version(int ver) { rs_vfile_File_set_version(this, ver); }
char *File::get_full_path() { return rs_vfile_File_get_full_path(this); }
bool File::find(const char *name, int id) { return rs_vfile_File_find(this, name, id); }
int File::open_found(int mode) { return rs_vfile_File_open_found(this, mode); }
int File::open(const char *name, int mode, int id) { return rs_vfile_File_open(this, name, mode, id); }
int File::close() { return rs_vfile_File_close(this); }
int File::get_async_status() { return rs_vfile_File_get_async_status(this); }
int File::size(const char *name, int id) { return rs_vfile_File_size(this, name, id); }
int File::seek(int pos, int origin) { return rs_vfile_File_seek(this, pos, origin); }
int File::tell() { return rs_vfile_File_tell(this); }
bool File::eof() { return rs_vfile_File_eof(this); }
int File::error() { return rs_vfile_File_error(this); }
bool File::is_open() { return rs_vfile_File_is_open(this); }
int File::Delete(const char *name, int id) { return rs_vfile_File_Delete(this, name, id); }
int File::make_backup(const char *nn, const char *name, int id) { return rs_vfile_File_make_backup(this, nn, name, id); }

void File::read_String_raw(File *f, String *s) { rs_vfile_File_read_String_raw(f, s); }
bool File::read_bool(int mv, bool def) { return rs_vfile_File_read_bool(this, mv, def); }
char File::read_int8(int mv, char def) { return rs_vfile_File_read_int8(this, mv, def); }
ubyte File::read_uint8(int mv, ubyte def) { return rs_vfile_File_read_uint8(this, mv, def); }
short File::read_int16(int mv, short def) { return rs_vfile_File_read_int16(this, mv, def); }
ushort File::read_uint16(int mv, ushort def) { return rs_vfile_File_read_uint16(this, mv, def); }
int File::read_int(int mv, int def) { return rs_vfile_File_read_int(this, mv, def); }
unsigned int File::read_uint(int mv, unsigned int def) { return rs_vfile_File_read_uint(this, mv, def); }
float File::read_float(int mv, float def) { return rs_vfile_File_read_float(this, mv, def); }
void File::read_vector(vector3 *v, int mv, const vector3 *def) { rs_vfile_File_read_vector(this, v, mv, def); }
void File::read_quaternion(quaternion *q, int mv, const quaternion *def) { rs_vfile_File_read_quaternion(this, q, mv, def); }
void File::read_matrix(matrix *m, int mv, const matrix *def) { rs_vfile_File_read_matrix(this, m, mv, def); }
void File::read_matrix43(matrix43 *m, int mv, const matrix43 *def) { rs_vfile_File_read_matrix43(this, m, mv, def); }
void File::read_String(String *s, int mv, const char *def) { rs_vfile_File_read_String(this, s, mv, def); }
void File::read_string_buf(char *b, int max, int mv, const char *def) { rs_vfile_File_read_string_buf(this, b, max, mv, def); }
void File::read_string(char *b, int max, int mv, const char *def) { rs_vfile_File_read_string(this, b, max, mv, def); }
int File::read_line(char *b, int size, int mv) { return rs_vfile_File_read_line(this, b, size, mv); }
int File::read(void *b, int len, int mv, int unused) { return rs_vfile_File_read(this, b, len, mv, unused); }
void File::write_bool(bool v) { rs_vfile_File_write_bool(this, v); }
void File::write_int8(char v) { rs_vfile_File_write_int8(this, v); }
void File::write_uint8(ubyte v) { rs_vfile_File_write_uint8(this, v); }
void File::write_int16(short v) { rs_vfile_File_write_int16(this, v); }
void File::write_uint16(ushort v) { rs_vfile_File_write_uint16(this, v); }
void File::write_int(int v) { rs_vfile_File_write_int(this, v); }
void File::write_uint(unsigned int v) { rs_vfile_File_write_uint(this, v); }
void File::write_float(float v) { rs_vfile_File_write_float(this, v); }
void File::write_vector(const vector3 *v) { rs_vfile_File_write_vector(this, v); }
void File::write_quaternion(const quaternion *q) { rs_vfile_File_write_quaternion(this, q); }
void File::write_matrix(const matrix *m) { rs_vfile_File_write_matrix(this, m); }
void File::write_matrix43(const matrix43 *m) { rs_vfile_File_write_matrix43(this, m); }
void File::write_string(const char *s, int len) { rs_vfile_File_write_string(this, s, len); }
void File::write_string_z(const char *s) { rs_vfile_File_write_string_z(this, s); }
void File::write(const void *b, int len) { rs_vfile_File_write(this, b, len); }
void File::write_line(const char *t, int len) { rs_vfile_File_write_line(this, t, len); }
void File::sync_uint8(ubyte *v, int mv, ubyte def) { rs_vfile_File_sync_uint8(this, v, mv, def); }
void File::sync_int16(short *v, int mv, short def) { rs_vfile_File_sync_int16(this, v, mv, def); }
void File::sync_uint16(ushort *v, int mv, ushort def) { rs_vfile_File_sync_uint16(this, v, mv, def); }
void File::sync_int(int *v, int mv, int def) { rs_vfile_File_sync_int(this, v, mv, def); }
void File::sync_uint(unsigned int *v, int mv, unsigned int def) { rs_vfile_File_sync_uint(this, v, mv, def); }
void File::sync_float(float *v, int mv, float def) { rs_vfile_File_sync_float(this, v, mv, def); }
void File::sync_vector(vector3 *v, int mv, const vector3 *def) { rs_vfile_File_sync_vector(this, v, mv, def); }
void File::sync_quaternion(quaternion *q, int mv, const quaternion *def) { rs_vfile_File_sync_quaternion(this, q, mv, def); }
void File::sync_matrix(matrix *m, int mv, const matrix *def) { rs_vfile_File_sync_matrix(this, m, mv, def); }
void File::sync_string_buf(char *b, int size, int mv, const char *def) { rs_vfile_File_sync_string_buf(this, b, size, mv, def); }
void File::sync_bytes(void *b, int len, int mv) { rs_vfile_File_sync_bytes(this, b, len, mv); }

int file_read_vector_array(File *f, vector3 *v, int n, int mv, const vector3 *def) { return rs_vfile_file_read_vector_array(f, v, n, mv, def); }
int file_write_vector_array(File *f, const vector3 *v, int n) { return rs_vfile_file_write_vector_array(f, v, n); }
void file_sync_vector_array(File *f, vector3 *v, int n, int mv, const vector3 *def) { rs_vfile_file_sync_vector_array(f, v, n, mv, def); }
void file_sync_float_pair_array(File *f, vector2 *v, int n, int mv, const vector2 *def) { rs_vfile_file_sync_float_pair_array(f, v, n, mv, def); }
int file_read_int16_array(File *f, short *v, int n) { return rs_vfile_file_read_int16_array(f, v, n); }
int file_write_int16_array(File *f, const short *v, int n) { return rs_vfile_file_write_int16_array(f, v, n); }
void file_sync_int16_array(File *f, short *v, int n) { rs_vfile_file_sync_int16_array(f, v, n); }

#else // RUST_VFILE_CHECK

// ==== --rust-check: the C++ first (live, recorded), then the Rust (replayed), compared =======================================

static rg_snapshot S;
// The difftest compares every call (src/rust/pathfinding/src/vfile/difftest.cpp sets it).
extern "C" int rust_vfile_sample_all;
int rust_vfile_sample_all;
static unsigned long long entries[F_COUNT];
static bool vf_sample(int f)
{
    if (rust_vfile_sample_all)
        return true;
    unsigned long long n = ++entries[f];
    return n <= 2000 || (n & 63) == 0;
}

// The caller's output buffers: the Rust writes a scratch copy (prefilled before the C++ runs).
enum { VF_OUTS = 4, VF_OUT_MAX = 0x400000 };   // a save is one write of about 270 KB, a table one read
struct vf_out {
    void *real;
    unsigned char *scr;
    size_t n;
    size_t cmp;    // bytes compared after (default n; read_line sets it from the result)
    bool cstr;     // no prefill (the caller's size is unknown); compared up to the C++'s terminator
};
static vf_out outs[VF_OUTS];
static int nouts;
static bool vf_skip;
static unsigned char *scratch_mem;
static size_t scratch_cap, scratch_used;

static void *vf_out_add(void *real, size_t n)
{
    if (!real)
        return NULL;
    for (int i = 0; i < S.nr; i++)
        if ((unsigned char *)real >= (unsigned char *)S.r[i].p && (unsigned char *)real < (unsigned char *)S.r[i].p + S.r[i].n)
            return real;
    if (n > VF_OUT_MAX || nouts >= VF_OUTS) {
        vf_skip = true;
        return real;
    }
    for (int i = 0; i < nouts; i++)
        if (outs[i].real == real && outs[i].n >= n)
            return outs[i].scr;
    if (scratch_used + n + 16 > scratch_cap) {
        // Grown only between comparisons (no pointer into it is live then): reserve enough at the first call.
        vf_skip = true;
        return real;
    }
    vf_out &o = outs[nouts++];
    o.real = real;
    o.scr = scratch_mem + scratch_used;
    o.n = n;
    o.cmp = n;
    o.cstr = false;
    scratch_used += (n + 15) & ~(size_t)15;
    return o.scr;
}
// A string output with the size -1 (s3d.cpp's sync_string_buf(name, -1, ...): the C++ takes 0xffff and the real buffer is
// smaller): only its current string (up to its first NUL, as strnlen reads it) is copied before the C++ runs, not
// 64 KB; compared up to the shorter string's terminator (the File's state, position and error, is compared in full).
static void *vf_out_cstr(void *real)
{
    void *s = vf_out_add(real, 0x10001);
    if (s != real) {
        vf_out &o = outs[nouts - 1];
        o.cstr = true;
        memset(s, 0, 0x10001);
        size_t k = strnlen((const char *)real, 0x10000);
        memcpy(s, real, k);
        o.cmp = k + 1;
    }
    return s;
}
// An input pointer that lies inside an output buffer is given to the Rust inside the copy (in-place calls).
template <class T> static T *vf_map(T *p)
{
    for (int i = 0; i < nouts; i++) {
        const unsigned char *r = (const unsigned char *)outs[i].real;
        if ((const unsigned char *)p >= r && (const unsigned char *)p < r + outs[i].n)
            return (T *)(outs[i].scr + ((const unsigned char *)p - r));
    }
    return p;
}
static void vf_begin_snap()
{
    rg_snap_clear(&S);
    nouts = 0;
    vf_skip = false;
    if (!scratch_mem) {
        scratch_cap = VF_OUT_MAX + 4 * 0x10000;
        scratch_mem = (unsigned char *)malloc(scratch_cap);
    }
    scratch_used = 0;
}
static void snap_slots()
{
    for (int i = 0; i < FILE_MAX_OPEN; i++) {
        static const char *const hn[4] = { "slot0", "slot1", "slot2", "slot3" };
        static const char *const tn[4] = { "slot0.tail", "slot1.tail", "slot2.tail", "slot3.tail" };
        rg_snap_add(&S, hn[i], &file_slots[i], offsetof(file_slot, buffer));
        rg_snap_add(&S, tn[i], &file_slots[i].fp, sizeof(file_slot) - offsetof(file_slot, fp));
    }
}
static void snap_file(File *f)
{
    if (!f)
        return;
    rg_snap_add(&S, "File", f, sizeof(File));
    snap_slots();
    if (f->slot >= 0 && f->slot < FILE_MAX_OPEN)
        rg_snap_add(&S, "slot.buffer", file_slots[f->slot].buffer, FILE_BUFFER_SIZE);
    RG_SNAP_VAR(&S, file_last_path_id);
    RG_SNAP_VAR(&S, file_last_ext);
}
static void snap_reader(FileReader *r)
{
    rg_snap_add(&S, "FileReader", r, sizeof(FileReader));
    if (r->mode == 0)
        snap_file(r->file);
}
static void snap_paths()
{
    RG_SNAP_VAR(&S, file_path_table);
    RG_SNAP_VAR(&S, file_root_exts_set);
    rg_snap_add(&S, "file_string_pool", &file_string_pool, sizeof(StringPool));
    if (file_string_pool.pool && file_string_pool.max_length > 0)
        rg_snap_add(&S, "file_string_pool.pool", file_string_pool.pool, (size_t)file_string_pool.max_length);
}
static void snap_roots()
{
    rg_snap_add(&S, "install_path", install_path, 0x100);
    RG_SNAP_VAR(&S, cd_root_path);
}

static void w_start_record()
{
    w_ncalls = 0;
    w_nbytes = 0;
    w_next = 0;
    w_mode = W_RECORD;
}
static void w_start_replay(rg_check *k)
{
    w_mode = W_REPLAY;
    w_chk = k;
    w_bad = false;
    w_next = 0;
}
static void w_end_replay(rg_check *k)
{
    w_mode = W_PASS;
    if (!w_bad && w_next != w_ncalls) {
        world_mismatch++;
        rg_note(k, " world calls: rs made %u, cpp %u (next cpp %s);", (unsigned)w_next, (unsigned)w_ncalls,
                k_names[w_calls[w_next].kind]);
    }
    w_chk = NULL;
}

template <class R> static void ck(rg_check *k, R r, R c) { rg_ck_i(k, "result", (long long)r, (long long)c); }
static void ck(rg_check *k, float r, float c) { rg_ck_f(k, "result", r, c); }
// A pointer result: the same pointer, or the same place in an output buffer, or two empty strings (file_get_ext's "").
static void ck(rg_check *k, char *r, char *c)
{
    if (r == c)
        return;
    for (int i = 0; i < nouts; i++)
        if ((unsigned char *)r >= outs[i].scr && (unsigned char *)r < outs[i].scr + outs[i].n &&
            (unsigned char *)r - outs[i].scr == (unsigned char *)c - (unsigned char *)outs[i].real)
            return;
    if (r && c && !*r && !*c)
        return;
    rg_ck_p(k, "result", r, c);
}
struct vf_void {
    bool operator==(const vf_void &) const { return true; }
};
static void ck(rg_check *, vf_void, vf_void) {}

// One comparison. snap: adds the state ranges and the output buffers (vf_out_add) and sets the Rust's arguments; cpp
// and rs: the two sides (rs sees the scratch pointers). A call the snapshot cannot hold runs the C++ alone.
template <class R, class Snap, class Cpp, class Rs>
static R vf_cmp(int f, Snap snap, Cpp cpp, Rs rs)
{
    if (rg_nested(&M, f))
        return cpp();
    if (!vf_sample(f)) {
        M.cpp[f]++;
        sampled_out++;
        return cpp();
    }
    vf_begin_snap();
    snap();
    if (vf_skip || S.overflow != S.overflow0) {
        S.overflow = S.overflow0;
        M.cpp[f]++;
        skipped_large++;
        return cpp();
    }
    rg_check k;
    rg_begin(&k, &M, f);
    rg_snap_save(&S);
    for (int i = 0; i < nouts; i++)
        if (!outs[i].cstr)
            memcpy(outs[i].scr, outs[i].real, outs[i].n);
    w_start_record();
    M.cpp[f]++;
    R c = cpp();
    w_mode = W_PASS;
    rg_snap_mid(&S);
    w_start_replay(&k);
    R r = rs();
    w_end_replay(&k);
    rg_snap_compare(&S, &k, false);
    for (int i = 0; i < nouts; i++) {
        size_t n = outs[i].cmp < outs[i].n ? outs[i].cmp : outs[i].n;
        if (outs[i].cstr) {
            // The caller's old bytes past its first NUL were not copied, and a short read leaves some of them in place:
            // the two strings are compared up to the shorter one's terminator.
            size_t a = strnlen((const char *)outs[i].real, outs[i].n - 1), b = strnlen((const char *)outs[i].scr, outs[i].n - 1);
            n = a < b ? a : b;
        }
        if (memcmp(outs[i].scr, outs[i].real, n)) {
            size_t o = 0;
            while (outs[i].scr[o] == ((unsigned char *)outs[i].real)[o])
                o++;
            rg_note(&k, " out%d +0x%x rs %02x cpp %02x;", i, (unsigned)o, outs[i].scr[o], ((unsigned char *)outs[i].real)[o]);
        }
    }
    ck(&k, r, c);
    rg_snap_copy_in(&S, S.first);   // the C++'s end state stands
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return c;
}
#define VOIDF(...) [&]() { __VA_ARGS__; return vf_void(); }
#define CMP_V(f, snap, cpp, rs) (void)vf_cmp<vf_void>(f, [&]() { snap; }, VOIDF(cpp), VOIDF(rs))
#define CMP(R, f, snap, cpp, rs) return vf_cmp<R>(f, [&]() { snap; }, [&]() { return (R)(cpp); }, [&]() { return (R)(rs); })
// A pure getter (reads only): both sides on every call, the results compared.
template <class R, class Cpp, class Rs> static R vf_pure(int f, Cpp cpp, Rs rs)
{
    if (rg_nested(&M, f))
        return cpp();
    rg_check k;
    rg_begin(&k, &M, f);
    M.cpp[f]++;
    R c = cpp();
    R r = rs();
    ck(&k, r, c);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return c;
}
#define PURE(R, f, cpp, rs) return vf_pure<R>(f, [&]() { return (R)(cpp); }, [&]() { return (R)(rs); })
// The out buffer size of a C-string output whose length the call decides: up to `cap` bytes, never past the
// caller's NUL-terminated input it may copy (the C++ writes at most that).
static size_t dir_len(int id) { return id > 0 && id < FILE_MAX_PATHS && file_path_table[id].dir ? strlen(file_path_table[id].dir) : 0; }
static size_t path_out(const char *root, int id, const char *name)
{
    return strlen(root) + (id != 0 ? dir_len(id) + 1 : 0) + (name ? strlen(name) : 0) + 1;
}
static int check_flags_raw(File *f) { return file_slots[f->slot].mode & FILE_READ; }

// ---- The free functions ----
char *file_get_full_dir(int id, char *out)
{
    char *o;
    CMP(char *, F_get_full_dir, (o = (char *)vf_out_add(out, path_out(install_path, id, NULL))), cpp_file_get_full_dir(id, out),
        rs_vfile_file_get_full_dir(id, o));
}
char *file_make_path(int id, const char *name, char *out)
{
    char *o;
    CMP(char *, F_make_path, (o = (char *)vf_out_add(out, path_out(install_path, id, name))), cpp_file_make_path(id, name, out),
        rs_vfile_file_make_path(id, vf_map(name), o));
}
char *file_make_cd_path(int id, const char *name, char *out)
{
    char *o;
    CMP(char *, F_make_cd_path, (o = (char *)vf_out_add(out, path_out(cd_root_path, id, name))), cpp_file_make_cd_path(id, name, out),
        rs_vfile_file_make_cd_path(id, vf_map(name), o));
}
bool file_path_id_valid(int id) { PURE(bool, F_path_id_valid, cpp_file_path_id_valid(id), rs_vfile_file_path_id_valid(id)); }
void file_shutdown() { M.cpp[F_shutdown]++; cpp_file_shutdown(); }
void file_init(const char *path, int use_packfiles) { M.cpp[F_init]++; cpp_file_init(path, use_packfiles); }
int file_add_path(const char *dir, const char *exts)
{
    CMP(int, F_add_path, snap_paths(), cpp_file_add_path(dir, exts), rs_vfile_file_add_path(dir, exts));
}
void file_remove_path(int id) { CMP_V(F_remove_path, snap_paths(), cpp_file_remove_path(id), rs_vfile_file_remove_path(id)); }
void file_change_ext(char *out, const char *name, const char *ext)
{
    char *o;
    CMP_V(F_change_ext, (o = (char *)vf_out_add(out, strlen(name) + strlen(ext) + 2)), cpp_file_change_ext(out, name, ext),
          rs_vfile_file_change_ext(o, vf_map(name), vf_map(ext)));
}
void file_strip_ext(char *out, const char *name)
{
    char *o;
    CMP_V(F_strip_ext, (o = (char *)vf_out_add(out, strlen(name) + 1)), cpp_file_strip_ext(out, name),
          rs_vfile_file_strip_ext(o, vf_map(name)));
}
void file_get_filename(char *out, const char *path)
{
    char *o;
    CMP_V(F_get_filename, (o = (char *)vf_out_add(out, strlen(path) + 1)), cpp_file_get_filename(out, path),
          rs_vfile_file_get_filename(o, vf_map(path)));
}
char *file_get_ext(const char *name) { PURE(char *, F_get_ext, cpp_file_get_ext(name), rs_vfile_file_get_ext(name)); }
int file_make_path_dirs(int id) { CMP(int, F_make_path_dirs, (void)0, cpp_file_make_path_dirs(id), rs_vfile_file_make_path_dirs(id)); }
int file_make_dirs(const char *path) { CMP(int, F_make_dirs, (void)0, cpp_file_make_dirs(path), rs_vfile_file_make_dirs(path)); }
void vfile_raise_access_level()
{
    CMP_V(F_raise, (RG_SNAP_VAR(&S, vfile_access_level), rg_snap_add(&S, "string_buffer", string_buffer, 64)),
          cpp_vfile_raise_access_level(), rs_vfile_vfile_raise_access_level());
}
void vfile_lower_access_level()
{
    CMP_V(F_lower, (RG_SNAP_VAR(&S, vfile_access_level), rg_snap_add(&S, "string_buffer", string_buffer, 64)),
          cpp_vfile_lower_access_level(), rs_vfile_vfile_lower_access_level());
}
void file_find_files(file_find_list *l, int id, const char *pat, int flags, void *cb)
{
    M.cpp[F_find_files]++;
    cpp_file_find_files(l, id, pat, flags, cb);
}
bool file_exists_on_disk(const char *name, int id)
{
    CMP(bool, F_exists_on_disk, (void)0, cpp_file_exists_on_disk(name, id), rs_vfile_file_exists_on_disk(name, id));
}
bool file_delete(const char *name, int id) { CMP(bool, F_delete, (void)0, cpp_file_delete(name, id), rs_vfile_file_delete(name, id)); }
bool file_chdrive(int d) { CMP(bool, F_chdrive, (void)0, cpp_file_chdrive(d), rs_vfile_file_chdrive(d)); }
int file_chdir(const char *path) { CMP(int, F_chdir, (void)0, cpp_file_chdir(path), rs_vfile_file_chdir(path)); }
void file_set_cd_root(const char *path) { CMP_V(F_set_cd_root, snap_roots(), cpp_file_set_cd_root(path), rs_vfile_file_set_cd_root(path)); }

// ---- FileReader ----
void FileReader::attach_memory(void *buf, int size)
{
    CMP_V(F_fr_attach_memory, rg_snap_add(&S, "FileReader", this, sizeof(FileReader)), FRC(this)->attach_memory(buf, size), rs_vfile_FileReader_attach_memory(this, buf, size));
}
void FileReader::attach_file(File *f)
{
    CMP_V(F_fr_attach_file, rg_snap_add(&S, "FileReader", this, sizeof(FileReader)), FRC(this)->attach_file(f),
          rs_vfile_FileReader_attach_file(this, f));
}
int FileReader::tell() { PURE(int, F_fr_tell, FRC(this)->tell(), rs_vfile_FileReader_tell(this)); }
int FileReader::seek(int offset, int origin)
{
    CMP(int, F_fr_seek, snap_reader(this), FRC(this)->seek(offset, origin), rs_vfile_FileReader_seek(this, offset, origin));
}
int FileReader::eof() { PURE(int, F_fr_eof, FRC(this)->eof(), rs_vfile_FileReader_eof(this)); }
int FileReader::error() { PURE(int, F_fr_error, FRC(this)->error(), rs_vfile_FileReader_error(this)); }
int FileReader::read(void *buf, int len)
{
    void *o;
    CMP(int, F_fr_read, (snap_reader(this), o = vf_out_add(buf, len > 0 ? (size_t)len : 0)), FRC(this)->read(buf, len),
        rs_vfile_FileReader_read(this, o, len));
}
int FileReader::read_int() { CMP(int, F_fr_read_int, snap_reader(this), FRC(this)->read_int(), rs_vfile_FileReader_read_int(this)); }
float FileReader::read_float() { CMP(float, F_fr_read_float, snap_reader(this), FRC(this)->read_float(), rs_vfile_FileReader_read_float(this)); }
short FileReader::read_int16() { CMP(short, F_fr_read_int16, snap_reader(this), FRC(this)->read_int16(), rs_vfile_FileReader_read_int16(this)); }
ushort FileReader::read_uint16() { CMP(ushort, F_fr_read_uint16, snap_reader(this), FRC(this)->read_uint16(), rs_vfile_FileReader_read_uint16(this)); }
char FileReader::read_int8() { CMP(char, F_fr_read_int8, snap_reader(this), FRC(this)->read_int8(), rs_vfile_FileReader_read_int8(this)); }
ubyte FileReader::read_uint8() { CMP(ubyte, F_fr_read_uint8, snap_reader(this), FRC(this)->read_uint8(), rs_vfile_FileReader_read_uint8(this)); }
void FileReader::read_vector(vector3 *out)
{
    vector3 *o;
    CMP_V(F_fr_read_vector, (snap_reader(this), o = (vector3 *)vf_out_add(out, 12)), FRC(this)->read_vector(out),
          rs_vfile_FileReader_read_vector(this, o));
}
void FileReader::read_quaternion(quaternion *out)
{
    quaternion *o;
    CMP_V(F_fr_read_quaternion, (snap_reader(this), o = (quaternion *)vf_out_add(out, 16)), FRC(this)->read_quaternion(out),
          rs_vfile_FileReader_read_quaternion(this, o));
}
void FileReader::read_string(char *buf, int max)
{
    char *o;
    CMP_V(F_fr_read_string, (snap_reader(this), o = (char *)(max >= 0 ? vf_out_add(buf, (size_t)max + 1) : vf_out_cstr(buf))),
          FRC(this)->read_string(buf, max), rs_vfile_FileReader_read_string(this, o, max));
}

// ---- File ----
bool File::find_at(const char *path, PackfileEntry **entry, bool up)
{
    PackfileEntry **e;
    CMP(bool, F_find_at, (snap_file(this), e = (PackfileEntry **)vf_out_add(entry, sizeof *entry)), FC(this)->find_at(path, entry, up),
        rs_vfile_File_find_at(this, vf_map(path), e, up));
}
bool File::find_in_path(const char *name, int id, PackfileEntry **entry, bool up)
{
    PackfileEntry **e;
    CMP(bool, F_find_in_path, (snap_file(this), e = (PackfileEntry **)vf_out_add(entry, sizeof *entry)),
        FC(this)->find_in_path(name, id, entry, up), rs_vfile_File_find_in_path(this, vf_map(name), id, e, up));
}
bool File::is_absolute_path(const char *name) { PURE(bool, F_is_absolute_path, FC(this)->is_absolute_path(name), rs_vfile_File_is_absolute_path(this, name)); }
bool File::get_packfile_path(char *out, int *offset, int max)
{
    char *o;
    int *po;
    CMP(bool, F_get_packfile_path, (o = (char *)vf_out_add(out, max > 0 ? (size_t)max : 0), po = (int *)vf_out_add(offset, 4)),
        FC(this)->get_packfile_path(out, offset, max), rs_vfile_File_get_packfile_path(this, o, po, max));
}
int File::find_free_slot() { PURE(int, F_find_free_slot, FC(this)->find_free_slot(), rs_vfile_File_find_free_slot(this)); }
int File::check_flags(int mask) { PURE(int, F_check_flags, FC(this)->check_flags(mask), rs_vfile_File_check_flags(this, mask)); }
bool File::check_version(int mv) { PURE(bool, F_check_version, FC(this)->check_version(mv), rs_vfile_File_check_version(this, mv)); }
int File::get_version() { PURE(int, F_get_version, FC(this)->get_version(), rs_vfile_File_get_version(this)); }
void File::set_version(int ver) { CMP_V(F_set_version, snap_slots(), FC(this)->set_version(ver), rs_vfile_File_set_version(this, ver)); }
char *File::get_full_path() { PURE(char *, F_get_full_path, FC(this)->get_full_path(), rs_vfile_File_get_full_path(this)); }
bool File::find(const char *name, int id)
{
    CMP(bool, F_find, snap_file(this), FC(this)->find(name, id), rs_vfile_File_find(this, vf_map(name), id));
}
int File::open_found(int mode) { CMP(int, F_open_found, snap_file(this), FC(this)->open_found(mode), rs_vfile_File_open_found(this, mode)); }
int File::open(const char *name, int mode, int id)
{
    CMP(int, F_open, snap_file(this), FC(this)->open(name, mode, id), rs_vfile_File_open(this, name, mode, id));
}
int File::close() { CMP(int, F_close, snap_file(this), FC(this)->close(), rs_vfile_File_close(this)); }
int File::get_async_status() { CMP(int, F_get_async_status, snap_file(this), FC(this)->get_async_status(), rs_vfile_File_get_async_status(this)); }
int File::size(const char *name, int id) { CMP(int, F_size, snap_file(this), FC(this)->size(name, id), rs_vfile_File_size(this, name, id)); }
int File::seek(int pos, int origin) { CMP(int, F_seek, snap_file(this), FC(this)->seek(pos, origin), rs_vfile_File_seek(this, pos, origin)); }
int File::tell() { PURE(int, F_tell, FC(this)->tell(), rs_vfile_File_tell(this)); }
bool File::eof() { PURE(bool, F_eof, FC(this)->eof(), rs_vfile_File_eof(this)); }
int File::error() { PURE(int, F_error, FC(this)->error(), rs_vfile_File_error(this)); }
bool File::is_open() { PURE(bool, F_is_open, FC(this)->is_open(), rs_vfile_File_is_open(this)); }
int File::Delete(const char *name, int id) { CMP(int, F_Delete, snap_file(this), FC(this)->Delete(name, id), rs_vfile_File_Delete(this, name, id)); }
int File::make_backup(const char *nn, const char *name, int id)
{
    CMP(int, F_make_backup, snap_file(this), FC(this)->make_backup(nn, name, id), rs_vfile_File_make_backup(this, nn, name, id));
}

void File::read_String_raw(File *f, String *s) { M.cpp[F_read_String_raw]++; File_vf_cpp::read_String_raw(FC(f), s); }
bool File::read_bool(int mv, bool def) { CMP(bool, F_read_bool, snap_file(this), FC(this)->read_bool(mv, def), rs_vfile_File_read_bool(this, mv, def)); }
char File::read_int8(int mv, char def) { CMP(char, F_read_int8, snap_file(this), FC(this)->read_int8(mv, def), rs_vfile_File_read_int8(this, mv, def)); }
ubyte File::read_uint8(int mv, ubyte def) { CMP(ubyte, F_read_uint8, snap_file(this), FC(this)->read_uint8(mv, def), rs_vfile_File_read_uint8(this, mv, def)); }
short File::read_int16(int mv, short def) { CMP(short, F_read_int16, snap_file(this), FC(this)->read_int16(mv, def), rs_vfile_File_read_int16(this, mv, def)); }
ushort File::read_uint16(int mv, ushort def) { CMP(ushort, F_read_uint16, snap_file(this), FC(this)->read_uint16(mv, def), rs_vfile_File_read_uint16(this, mv, def)); }
int File::read_int(int mv, int def) { CMP(int, F_read_int, snap_file(this), FC(this)->read_int(mv, def), rs_vfile_File_read_int(this, mv, def)); }
unsigned int File::read_uint(int mv, unsigned int def) { CMP(unsigned int, F_read_uint, snap_file(this), FC(this)->read_uint(mv, def), rs_vfile_File_read_uint(this, mv, def)); }
float File::read_float(int mv, float def) { CMP(float, F_read_float, snap_file(this), FC(this)->read_float(mv, def), rs_vfile_File_read_float(this, mv, def)); }
void File::read_vector(vector3 *v, int mv, const vector3 *def)
{
    vector3 *o;
    CMP_V(F_read_vector, (snap_file(this), o = (vector3 *)vf_out_add(v, 12)), FC(this)->read_vector(v, mv, def),
          rs_vfile_File_read_vector(this, o, mv, vf_map(def)));
}
void File::read_quaternion(quaternion *q, int mv, const quaternion *def)
{
    quaternion *o;
    CMP_V(F_read_quaternion, (snap_file(this), o = (quaternion *)vf_out_add(q, 16)), FC(this)->read_quaternion(q, mv, def),
          rs_vfile_File_read_quaternion(this, o, mv, vf_map(def)));
}
void File::read_matrix(matrix *m, int mv, const matrix *def)
{
    matrix *o;
    CMP_V(F_read_matrix, (snap_file(this), o = (matrix *)vf_out_add(m, 36)), FC(this)->read_matrix(m, mv, def),
          rs_vfile_File_read_matrix(this, o, mv, vf_map(def)));
}
void File::read_matrix43(matrix43 *m, int mv, const matrix43 *def)
{
    matrix43 *o;
    CMP_V(F_read_matrix43, (snap_file(this), o = (matrix43 *)vf_out_add(m, 48)), FC(this)->read_matrix43(m, mv, def),
          rs_vfile_File_read_matrix43(this, o, mv, vf_map(def)));
}
void File::read_String(String *s, int mv, const char *def) { M.cpp[F_read_String]++; FC(this)->read_String(s, mv, def); }
void File::read_string_buf(char *b, int max, int mv, const char *def)
{
    char *o;
    int m = max == -1 ? 0xffff : max;
    CMP_V(F_read_string_buf, (snap_file(this), o = (char *)(max == -1 ? vf_out_cstr(b) : vf_out_add(b, m > 0 ? (size_t)m : 1))),
          FC(this)->read_string_buf(b, max, mv, def), rs_vfile_File_read_string_buf(this, o, max, mv, def));
}
void File::read_string(char *b, int max, int mv, const char *def)
{
    char *o;
    int m = max == -1 ? 0xffff : max;
    CMP_V(F_read_string, (snap_file(this), o = (char *)(max == -1 ? vf_out_cstr(b) : vf_out_add(b, m >= 0 ? (size_t)m + 1 : 1))),
          FC(this)->read_string(b, max, mv, def), rs_vfile_File_read_string(this, o, max, mv, def));
}
// read_line writes up to the line's end (its size argument is never used): the Rust writes a 64 KB copy, compared up
// to the C++'s terminator.
int File::read_line(char *b, int size, int mv)
{
    if (rg_nested(&M, F_read_line))
        return FC(this)->read_line(b, size, mv);
    if (!vf_sample(F_read_line)) {
        M.cpp[F_read_line]++;
        sampled_out++;
        return FC(this)->read_line(b, size, mv);
    }
    vf_begin_snap();
    snap_file(this);
    vf_out &o = outs[nouts++];
    o.real = b;
    o.scr = scratch_mem;
    o.n = 0x10000;
    o.cmp = 0;
    scratch_used = 0x10000;
    rg_check k;
    rg_begin(&k, &M, F_read_line);
    rg_snap_save(&S);
    w_start_record();
    M.cpp[F_read_line]++;
    int c = FC(this)->read_line(b, size, mv);
    w_mode = W_PASS;
    rg_snap_mid(&S);
    w_start_replay(&k);
    int r = rs_vfile_File_read_line(this, (char *)o.scr, size, mv);
    w_end_replay(&k);
    rg_snap_compare(&S, &k, false);
    if (c >= 0 && c < 0x10000 && memcmp(o.scr, b, (size_t)c + 1))
        rg_note(&k, " line differs;");
    rg_ck_i(&k, "result", r, c);
    rg_snap_copy_in(&S, S.first);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
    return c;
}
int File::read(void *b, int len, int mv, int unused)
{
    void *o;
    CMP(int, F_read, (snap_file(this), o = vf_out_add(b, len > 0 ? (size_t)len : 0)), FC(this)->read(b, len, mv, unused),
        rs_vfile_File_read(this, o, len, mv, unused));
}
#define WRITE_V(F, call_cpp, call_rs) CMP_V(F, snap_file(this), call_cpp, call_rs)
void File::write_bool(bool v) { WRITE_V(F_write_bool, FC(this)->write_bool(v), rs_vfile_File_write_bool(this, v)); }
void File::write_int8(char v) { WRITE_V(F_write_int8, FC(this)->write_int8(v), rs_vfile_File_write_int8(this, v)); }
void File::write_uint8(ubyte v) { WRITE_V(F_write_uint8, FC(this)->write_uint8(v), rs_vfile_File_write_uint8(this, v)); }
void File::write_int16(short v) { WRITE_V(F_write_int16, FC(this)->write_int16(v), rs_vfile_File_write_int16(this, v)); }
void File::write_uint16(ushort v) { WRITE_V(F_write_uint16, FC(this)->write_uint16(v), rs_vfile_File_write_uint16(this, v)); }
void File::write_int(int v) { WRITE_V(F_write_int, FC(this)->write_int(v), rs_vfile_File_write_int(this, v)); }
void File::write_uint(unsigned int v) { WRITE_V(F_write_uint, FC(this)->write_uint(v), rs_vfile_File_write_uint(this, v)); }
void File::write_float(float v) { WRITE_V(F_write_float, FC(this)->write_float(v), rs_vfile_File_write_float(this, v)); }
void File::write_vector(const vector3 *v) { WRITE_V(F_write_vector, FC(this)->write_vector(v), rs_vfile_File_write_vector(this, v)); }
void File::write_quaternion(const quaternion *q) { WRITE_V(F_write_quaternion, FC(this)->write_quaternion(q), rs_vfile_File_write_quaternion(this, q)); }
void File::write_matrix(const matrix *m) { WRITE_V(F_write_matrix, FC(this)->write_matrix(m), rs_vfile_File_write_matrix(this, m)); }
void File::write_matrix43(const matrix43 *m) { WRITE_V(F_write_matrix43, FC(this)->write_matrix43(m), rs_vfile_File_write_matrix43(this, m)); }
void File::write_string(const char *s, int len) { WRITE_V(F_write_string, FC(this)->write_string(s, len), rs_vfile_File_write_string(this, s, len)); }
void File::write_string_z(const char *s) { WRITE_V(F_write_string_z, FC(this)->write_string_z(s), rs_vfile_File_write_string_z(this, s)); }
// The cipher encrypts the caller's buffer in place for the fwrite and decrypts it again: the Rust gets a copy.
void File::write(const void *b, int len)
{
    void *o;
    CMP_V(F_write, (snap_file(this), o = vf_out_add((void *)b, len > 0 ? (size_t)len : 0)), FC(this)->write(b, len),
          rs_vfile_File_write(this, o ? o : b, len));
}
void File::write_line(const char *t, int len) { WRITE_V(F_write_line, FC(this)->write_line(t, len), rs_vfile_File_write_line(this, t, len)); }
void File::sync_uint8(ubyte *v, int mv, ubyte def)
{
    ubyte *o;
    CMP_V(F_sync_uint8, (snap_file(this), o = (ubyte *)vf_out_add(v, 1)), FC(this)->sync_uint8(v, mv, def), rs_vfile_File_sync_uint8(this, o, mv, def));
}
void File::sync_int16(short *v, int mv, short def)
{
    short *o;
    CMP_V(F_sync_int16, (snap_file(this), o = (short *)vf_out_add(v, 2)), FC(this)->sync_int16(v, mv, def), rs_vfile_File_sync_int16(this, o, mv, def));
}
void File::sync_uint16(ushort *v, int mv, ushort def)
{
    ushort *o;
    CMP_V(F_sync_uint16, (snap_file(this), o = (ushort *)vf_out_add(v, 2)), FC(this)->sync_uint16(v, mv, def), rs_vfile_File_sync_uint16(this, o, mv, def));
}
void File::sync_int(int *v, int mv, int def)
{
    int *o;
    CMP_V(F_sync_int, (snap_file(this), o = (int *)vf_out_add(v, 4)), FC(this)->sync_int(v, mv, def), rs_vfile_File_sync_int(this, o, mv, def));
}
void File::sync_uint(unsigned int *v, int mv, unsigned int def)
{
    unsigned int *o;
    CMP_V(F_sync_uint, (snap_file(this), o = (unsigned int *)vf_out_add(v, 4)), FC(this)->sync_uint(v, mv, def), rs_vfile_File_sync_uint(this, o, mv, def));
}
void File::sync_float(float *v, int mv, float def)
{
    float *o;
    CMP_V(F_sync_float, (snap_file(this), o = (float *)vf_out_add(v, 4)), FC(this)->sync_float(v, mv, def), rs_vfile_File_sync_float(this, o, mv, def));
}
void File::sync_vector(vector3 *v, int mv, const vector3 *def)
{
    vector3 *o;
    CMP_V(F_sync_vector, (snap_file(this), o = (vector3 *)vf_out_add(v, 12)), FC(this)->sync_vector(v, mv, def),
          rs_vfile_File_sync_vector(this, o, mv, vf_map(def)));
}
void File::sync_quaternion(quaternion *q, int mv, const quaternion *def)
{
    quaternion *o;
    CMP_V(F_sync_quaternion, (snap_file(this), o = (quaternion *)vf_out_add(q, 16)), FC(this)->sync_quaternion(q, mv, def),
          rs_vfile_File_sync_quaternion(this, o, mv, vf_map(def)));
}
void File::sync_matrix(matrix *m, int mv, const matrix *def)
{
    matrix *o;
    CMP_V(F_sync_matrix, (snap_file(this), o = (matrix *)vf_out_add(m, 36)), FC(this)->sync_matrix(m, mv, def),
          rs_vfile_File_sync_matrix(this, o, mv, vf_map(def)));
}
void File::sync_string_buf(char *b, int size, int mv, const char *def)
{
    char *o;
    int m = size == -1 ? 0xffff : size;
    // Written as strlen + 1 bytes, read as at most m bytes.
    size_t n = check_flags_raw(this) ? (m > 0 ? (size_t)m : 1) : strlen(b) + 1;
    bool rd = check_flags_raw(this) != 0;
    CMP_V(F_sync_string_buf, (snap_file(this), o = (char *)(rd && size == -1 ? vf_out_cstr(b) : vf_out_add(b, n))), FC(this)->sync_string_buf(b, size, mv, def),
          rs_vfile_File_sync_string_buf(this, o, size, mv, def));
}
void File::sync_bytes(void *b, int len, int mv)
{
    void *o;
    CMP_V(F_sync_bytes, (snap_file(this), o = vf_out_add(b, len > 0 ? (size_t)len : 0)), FC(this)->sync_bytes(b, len, mv),
          rs_vfile_File_sync_bytes(this, o ? o : b, len, mv));
}

// ---- The array helpers ----
int file_read_vector_array(File *f, vector3 *v, int n, int mv, const vector3 *def)
{
    vector3 *o;
    CMP(int, F_read_vector_array, (snap_file(f), o = (vector3 *)vf_out_add(v, n > 0 ? 12 * (size_t)n : 0)),
        cpp_file_read_vector_array(f, v, n, mv, def), rs_vfile_file_read_vector_array(f, o ? o : v, n, mv, vf_map(def)));
}
int file_write_vector_array(File *f, const vector3 *v, int n)
{
    CMP(int, F_write_vector_array, snap_file(f), cpp_file_write_vector_array(f, v, n), rs_vfile_file_write_vector_array(f, v, n));
}
void file_sync_vector_array(File *f, vector3 *v, int n, int mv, const vector3 *def)
{
    vector3 *o;
    CMP_V(F_sync_vector_array, (snap_file(f), o = (vector3 *)vf_out_add(v, n > 0 ? 12 * (size_t)n : 0)),
          cpp_file_sync_vector_array(f, v, n, mv, def), rs_vfile_file_sync_vector_array(f, o ? o : v, n, mv, vf_map(def)));
}
void file_sync_float_pair_array(File *f, vector2 *v, int n, int mv, const vector2 *def)
{
    vector2 *o;
    CMP_V(F_sync_float_pair_array, (snap_file(f), o = (vector2 *)vf_out_add(v, n > 0 ? 8 * (size_t)n : 0)),
          cpp_file_sync_float_pair_array(f, v, n, mv, def), rs_vfile_file_sync_float_pair_array(f, o ? o : v, n, mv, vf_map(def)));
}
int file_read_int16_array(File *f, short *v, int n)
{
    short *o;
    CMP(int, F_read_int16_array, (snap_file(f), o = (short *)vf_out_add(v, n > 0 ? 2 * (size_t)n : 0)),
        cpp_file_read_int16_array(f, v, n), rs_vfile_file_read_int16_array(f, o ? o : v, n));
}
int file_write_int16_array(File *f, const short *v, int n)
{
    CMP(int, F_write_int16_array, snap_file(f), cpp_file_write_int16_array(f, v, n), rs_vfile_file_write_int16_array(f, v, n));
}
void file_sync_int16_array(File *f, short *v, int n)
{
    short *o;
    CMP_V(F_sync_int16_array, (snap_file(f), o = (short *)vf_out_add(v, n > 0 ? 2 * (size_t)n : 0)),
          cpp_file_sync_int16_array(f, v, n), rs_vfile_file_sync_int16_array(f, o ? o : v, n));
}

#endif // RUST_VFILE_CHECK
#endif // RUST_VFILE
