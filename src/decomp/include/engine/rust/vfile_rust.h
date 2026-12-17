// engine/rust/vfile_rust.h - the Rust port's module vfile (round 7, 2026-12-16; src/rust/notes/vfile.md): the virtual
// files, vsdk/unnamed_vfile_0x5128b0.cpp, vsdk/unnamed_vfile_rw_0x525720.cpp and vsdk/unnamed_vfile_array_0x544e50.cpp.
// Not original source. Only with RUST_VFILE (tools/link-build.mjs --rust / --rust-check).
//
// The C++ reference bodies (the window device, src/rust/notes/README.md "Shared helpers"):
// - File's members: the units' definitions become members of File_vf_cpp (derived, no data of its own) under the SAME
//   names (a macro cannot rename `size` or `error`: they are also fields of file_slot), so a call between two bodies
//   stays C++; FileReader's likewise in FileReader_vf_cpp. The constructors and the destructor stay File's.
// - free functions: cpp_<name>.
// - the world (files, the CRT's and Win32's file calls, the packfiles, the progress bar, the FileTrace hooks): one set of
//   extern "C" shims vfile_w_* in modern/rust_vfile.cpp, called by the Rust and, in --rust-check, by the units (the
//   macros at the end of this header, which only the units see: VFILE_UNIT). Outside a comparison they make the call;
//   in a comparison the C++ side records each call and its result, the Rust side replays them (see the glue).
// The Rust exports are rs_vfile_<name> (src/rust/pathfinding/src/vfile.rs).
#ifndef ENGINE_RUST_VFILE_RUST_H
#define ENGINE_RUST_VFILE_RUST_H

#include <stdio.h>
#include <io.h>
#include <sys/stat.h>
#include "vsdk/vsdk.h"
#include "vsdk/vfile/file.h"

class String;
class vector2;
class vector3;
class quaternion;
class matrix;
class matrix43;
struct PackfileEntry;

struct File_vf_cpp : File {
    // unnamed_vfile_0x5128b0.cpp, ported
    bool find_at(const char *path, PackfileEntry **entry, bool use_packfiles);
    bool find_in_path(const char *name, int path_id, PackfileEntry **entry, bool use_packfiles);
    bool is_absolute_path(const char *name);
    bool get_packfile_path(char *out, int *offset, int max);
    int find_free_slot();
    int check_flags(int mask);
    bool check_version(int min_ver);
    int get_version();
    void set_version(int ver);
    char *get_full_path();
    bool find(const char *name, int path_id);
    int open_found(int mode);
    int open(const char *name, int mode, int path_id);
    int close();
    int get_async_status();
    int size(const char *name, int path_id);
    int seek(int pos, int origin);
    int tell();
    bool eof();
    int error();
    bool is_open();
    int Delete(const char *name, int path_id);
    int make_backup(const char *new_name, const char *name, int path_id);
    // unnamed_vfile_0x5128b0.cpp, not ported (scope ledger); public forwarders in the glue
    bool find_on_cd(const char *name, int path_id, bool use_packfiles);
    char *get_filename();
    void set_cipher_key(unsigned int key);
    int check_stream_error();
    bool is_in_packfile();
    int get_path_id();
    int get_attributes(const char *name, int path_id);
    int set_attributes(int flags, const char *name, int path_id);
    int clear_attributes(int flags, const char *name, int path_id);
    int calc_crc32(unsigned int *crc, const char *name, int path_id);
    // unnamed_vfile_rw_0x525720.cpp, ported
    static void read_String_raw(File_vf_cpp *f, String *s);
    bool read_bool(int min_ver, bool def);
    char read_int8(int min_ver, char def);
    ubyte read_uint8(int min_ver, ubyte def);
    short read_int16(int min_ver, short def);
    ushort read_uint16(int min_ver, ushort def);
    int read_int(int min_ver, int def);
    unsigned int read_uint(int min_ver, unsigned int def);
    float read_float(int min_ver, float def);
    void read_vector(vector3 *v, int min_ver, const vector3 *def);
    void read_quaternion(quaternion *q, int min_ver, const quaternion *def);
    void read_matrix(matrix *m, int min_ver, const matrix *def);
    void read_matrix43(matrix43 *m, int min_ver, const matrix43 *def);
    void read_String(String *s, int min_ver, const char *def);
    void read_string_buf(char *buf, int max, int min_ver, const char *def);
    void read_string(char *buf, int max, int min_ver, const char *def);
    int read_line(char *buf, int size, int min_ver);
    int read(void *buf, int len, int min_ver, int unused);
    void write_bool(bool v);
    void write_int8(char v);
    void write_uint8(ubyte v);
    void write_int16(short v);
    void write_uint16(ushort v);
    void write_int(int v);
    void write_uint(unsigned int v);
    void write_float(float v);
    void write_vector(const vector3 *v);
    void write_quaternion(const quaternion *q);
    void write_matrix(const matrix *m);
    void write_matrix43(const matrix43 *m);
    void write_string(const char *s, int len);
    void write_string_z(const char *s);
    void write(const void *buf, int len);
    void write_line(const char *text, int len);
    void sync_uint8(ubyte *v, int min_ver, ubyte def);
    void sync_int16(short *v, int min_ver, short def);
    void sync_uint16(ushort *v, int min_ver, ushort def);
    void sync_int(int *v, int min_ver, int def);
    void sync_uint(unsigned int *v, int min_ver, unsigned int def);
    void sync_float(float *v, int min_ver, float def);
    void sync_vector(vector3 *v, int min_ver, const vector3 *def);
    void sync_quaternion(quaternion *q, int min_ver, const quaternion *def);
    void sync_matrix(matrix *m, int min_ver, const matrix *def);
    void sync_string_buf(char *buf, int size, int min_ver, const char *def);
    void sync_bytes(void *buf, int len, int min_ver);
    // unnamed_vfile_rw_0x525720.cpp, not ported (scope ledger); public forwarders in the glue
    void read_String8(String *s, int min_ver, const char *def);
    int read_line_String(String *s, int min_ver);
    void sync_bool(bool *v, int min_ver, bool def);
    void sync_int8(char *v, int min_ver, char def);
    void sync_matrix43(matrix43 *m, int min_ver, const matrix43 *def);
    void sync_String(String *s, int min_ver, const char *def);
};

struct FileReader_vf_cpp : FileReader {
    void attach_memory(void *buf, int size);
    void attach_file(File *f);
    int tell();
    int seek(int offset, int origin);
    int eof();
    int error();
    int read(void *buf, int len);
    int read_int();
    float read_float();
    short read_int16();
    ushort read_uint16();
    char read_int8();
    ubyte read_uint8();
    void read_vector(vector3 *out);
    void read_quaternion(quaternion *out);
    void read_string(char *buf, int max);
};

// The free functions' C++ bodies.
char *cpp_file_get_full_dir(int path_id, char *out);
char *cpp_file_make_path(int path_id, const char *name, char *out);
char *cpp_file_make_cd_path(int path_id, const char *name, char *out);
bool cpp_file_path_id_valid(int path_id);
void cpp_file_shutdown();
void cpp_file_init(const char *path, int use_packfiles);
int cpp_file_add_path(const char *dir, const char *exts);
void cpp_file_remove_path(int path_id);
void cpp_file_change_ext(char *out, const char *name, const char *ext);
void cpp_file_strip_ext(char *out, const char *name);
void cpp_file_get_filename(char *out, const char *path);
char *cpp_file_get_ext(const char *name);
int cpp_file_make_path_dirs(int path_id);
int cpp_file_make_dirs(const char *path);
void cpp_vfile_raise_access_level();
void cpp_vfile_lower_access_level();
void cpp_file_find_files(file_find_list *list, int path_id, const char *pattern, int flags, void *callback);
bool cpp_file_exists_on_disk(const char *name, int path_id);
bool cpp_file_delete(const char *name, int path_id);
bool cpp_file_chdrive(int drive);
int cpp_file_chdir(const char *path);
void cpp_file_set_cd_root(const char *path);
int cpp_file_read_vector_array(File *f, vector3 *v, int count, int min_ver, const vector3 *def);
int cpp_file_write_vector_array(File *f, const vector3 *v, int count);
void cpp_file_sync_vector_array(File *f, vector3 *v, int count, int min_ver, const vector3 *def);
void cpp_file_sync_float_pair_array(File *f, vector2 *v, int count, int min_ver, const vector2 *def);
int cpp_file_read_int16_array(File *f, short *v, int count);
int cpp_file_write_int16_array(File *f, const short *v, int count);
void cpp_file_sync_int16_array(File *f, short *v, int count);

// ---- The world: shims in modern/rust_vfile.cpp ----------------------------------------------------------------------
// The x64 UCRT structures behind the CRT's macros (_stat -> _stat64i32, _findfirst -> _findfirst64i32).
extern "C" {
FILE *vfile_w_fopen(const char *path, const char *mode);
int vfile_w_fclose(FILE *fp);
size_t vfile_w_fread(void *buf, size_t size, size_t n, FILE *fp);
size_t vfile_w_fwrite(const void *buf, size_t size, size_t n, FILE *fp);
int vfile_w_fseek(FILE *fp, long off, int origin);
int vfile_w_setvbuf(FILE *fp, char *buf, int mode, size_t size);
int vfile_w_fileno(FILE *fp);
long vfile_w_filelength(int fd);
int vfile_w_stat(const char *path, void *st);
intptr_t vfile_w_findfirst(const char *pattern, void *fd);
int vfile_w_findnext(intptr_t h, void *fd);
int vfile_w_findclose(intptr_t h);
int vfile_w_mkdir(const char *path);
int vfile_w_unlink(const char *path);
int vfile_w_rename(const char *from, const char *to);
int vfile_w_set_attributes(const char *path, unsigned int a);   // SetFileAttributesA (BOOL)
unsigned int vfile_w_get_attributes(const char *path);         // GetFileAttributesA
int vfile_w_getdrive();
int vfile_w_chdrive(int drive);
int vfile_w_chdir(const char *path);
unsigned int vfile_w_get_module_file_name(char *buf, unsigned int size);
unsigned int vfile_w_get_short_path_name(const char *path, char *buf, unsigned int size);
int vfile_w_packfile_fopen(PackfileEntry *e);
int vfile_w_packfile_fclose(PackfileEntry *e);
int vfile_w_packfile_fread(void *buf, int size, int n, PackfileEntry *e, int unused);
int vfile_w_packfile_fseek(PackfileEntry *e, int off, int origin);
int vfile_w_packfile_fstatus(PackfileEntry *e);
int vfile_w_progress_update(int flags);
void vfile_w_ft_open(int slot, const char *path);
void vfile_w_ft_close(int slot);
void vfile_w_ft_write(int slot, const void *buf, int len);
}

// The units' world calls in --rust-check (the glue records or replays them in a comparison). Function-like, after the
// CRT's own object-like macros, so `struct _stat` and `struct _finddata_t` keep their names.
#if defined(VFILE_UNIT) && defined(RUST_VFILE_CHECK)
#define fopen(p, m) vfile_w_fopen(p, m)
#define fclose(f) vfile_w_fclose(f)
#define fread(b, s, n, f) vfile_w_fread(b, s, n, f)
#define fwrite(b, s, n, f) vfile_w_fwrite(b, s, n, f)
#define fseek(f, o, w) vfile_w_fseek(f, o, w)
#define setvbuf(f, b, m, s) vfile_w_setvbuf(f, b, m, s)
#define _fileno(f) vfile_w_fileno(f)
#define _filelength(d) vfile_w_filelength(d)
#define _stat64i32(p, s) vfile_w_stat(p, s)
#define _findfirst64i32(p, d) vfile_w_findfirst(p, d)
#define _findnext64i32(h, d) vfile_w_findnext(h, d)
#define _findclose(h) vfile_w_findclose(h)
#define _mkdir(p) vfile_w_mkdir(p)
#define _unlink(p) vfile_w_unlink(p)
#define rename(a, b) vfile_w_rename(a, b)
#define SetFileAttributesA(p, a) vfile_w_set_attributes(p, a)
#define GetFileAttributesA(p) vfile_w_get_attributes(p)
#define _getdrive() vfile_w_getdrive()
#define _chdrive(d) vfile_w_chdrive(d)
#define _chdir(p) vfile_w_chdir(p)
#define packfile_fopen(e) vfile_w_packfile_fopen(e)
#define packfile_fclose(e) vfile_w_packfile_fclose(e)
#define packfile_fread(b, s, n, e, u) vfile_w_packfile_fread(b, s, n, e, u)
#define packfile_fseek(e, o, w) vfile_w_packfile_fseek(e, o, w)
#define packfile_fstatus(e) vfile_w_packfile_fstatus(e)
#define progress_update(f) vfile_w_progress_update(f)
#define modern_ft_file_open(s, p) vfile_w_ft_open(s, p)
#define modern_ft_file_close(s) vfile_w_ft_close(s)
#define modern_ft_file_write(s, b, l) vfile_w_ft_write(s, b, l)
#endif

#endif
