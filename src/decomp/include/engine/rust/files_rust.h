// engine/rust/files_rust.h - the Rust port, round 7 (2026-12-16): the module `files` (vsdk/file_packfile.cpp,
// vsdk/unnamed_linefile_0x558340.cpp, vsdk/unnamed_crc32_0x5520d0.cpp, vsdk/stringpool.cpp, vsdk/cmdline.cpp,
// vsdk/registry.cpp, game/summoner_cd.cpp, vsdk/unnamed_build_stamp_0x52f450.cpp; src/rust/notes/files.md).
// Not original source. Used only under RUST_FILES (tools/link-build.mjs --rust / --rust-check, 64-bit clang).
//
// What it holds:
//   - the C++ reference classes of the window device (README, "Shared helpers"): each unit's ported member functions
//     become members of a class derived from the public one, with no data of its own, named cpp_<member>;
//   - the C++ reference names of the ported free functions (cpp_<name>);
//   - the Rust's exports (rs_files_*), its counters and their slots;
//   - the world calls (files_w_*): every call that reads or changes the world (files, the registry, the OS, the
//     clock, the heap, the screen) made by the Rust or, in --rust-check, by the units' C++ (their names are
//     #defined to these in the units under RUST_FILES_CHECK). In --rust they only pass the call on; in --rust-check
//     the glue records the C++'s calls and replays them to the Rust (modern/rust_files.cpp, "Check mode");
//   - the layout asserts of the structures the Rust mirrors (#[repr(C)] in src/rust/pathfinding/src/files.rs).
#ifndef ENGINE_RUST_FILES_RUST_H
#define ENGINE_RUST_FILES_RUST_H

#ifdef RUST_FILES

#include <windows.h>
#include <stdio.h>
#include <stddef.h>
#include <time.h>
#include "vsdk/vfile/packfile/file_packfile.h"
#include "vsdk/vfile/linefile.h"
#include "vsdk/os/crc32.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/os/cmdline.h"
#include "vsdk/os/registry.h"

class TextFile;

// ---- The window device's reference classes ---------------------------------------------------------------------------

struct Crc32_files_cpp : Crc32 {
    void cpp_init_table();
    void cpp_init();
    unsigned int cpp_update(const void *buf, int len);
    unsigned int cpp_get();
};
struct StringPool_files_cpp : StringPool {
    void cpp_Init(char *pool, int max_length, bool allocated);
    void cpp_Allocate(int max_length);
    void cpp_Reset();
    void cpp_Release();
    int cpp_GetLength();
    char *cpp_Add(const char *s);
    const char *cpp_AddUnique(const char *s);
    char *cpp_AddQuoted(TextFile *tf);
    const char *cpp_AddUniqueQuoted(TextFile *tf);
    void cpp_SetLength(unsigned int length);
};
struct CmdLineParam_files_cpp : CmdLineParam {
    void cpp_free_arg();
    bool cpp_found();
    int cpp_get_arg_int();
};
struct LineFile_files_cpp : LineFile {
    int cpp_open_read(const char *name, int size);
    int cpp_open_write(const char *name, bool append, int size);
    int cpp_detect_eol();
    int cpp_fill_buffer();
    void cpp_close();
    char *cpp_read_line(char *buf, int size);
    int cpp_write(const char *s);
    void cpp_flush();
};

// ---- The C++ reference names of the free functions ----------------------------------------------------------------------

void cpp_packfile_init();
void cpp_packfile_release_string_pool();
void cpp_packfile_lookup_insert(PackfileEntry *entry);
int cpp_packfile_check_header(Packfile *pf, packfile_header *header);
int cpp_packfile_read_directory(Packfile *pf, ubyte *sector, int num, int *index);
int cpp_packfile_hash(const char *name);
void cpp_packfile_assign_offsets(Packfile *pf, int first_sector);
int cpp_packfile_alloc_directory(Packfile *pf);
int cpp_packfile_load_cd(Packfile *pf);
int cpp_packfile_load_hdd(Packfile *pf);
int cpp_packfile_add(const char *name);
Packfile *cpp_packfile_find_packfile(const char *name);
PackfileEntry *cpp_packfile_find(const char *name);
int cpp_packfile_fopen(PackfileEntry *entry);
void cpp_packfile_fclose(PackfileEntry *entry);
int cpp_packfile_fseek(PackfileEntry *entry, int offset, int origin);
int cpp_packfile_fread(void *buf, int size, int count, PackfileEntry *entry, int unused);
int cpp_packfile_fstatus(PackfileEntry *entry);
int cpp_packfile_read_whole_file(char *buf, int size, const char *name);
int cpp_packfile_find_in_packfile(const char *vpp, const char *name, int *size, int *offset);

void cpp_cmdline_init(bool check_unknown, int unused);
void cpp_cmdline_free();
void cpp_cmdline_parse(char *cmd_line, bool check_unknown, bool skip_first);
void cpp_cmdline_split(char *cmd_line, bool skip_first);
void cpp_cmdline_match_params();
void cpp_cmdline_take_argument(CmdLineParam *param, int index);
void cpp_cmdline_check_unknown(char *cmd_line);

int cpp_os_registry_write(const char *subkey, const char *name, DWORD type, const void *data, DWORD size);
HKEY cpp_os_registry_resolve_key(char *out_path, const char *subkey);
HKEY cpp_os_registry_hkey_from_string(const char *s);
int cpp_os_registry_read(const char *subkey, const char *name, void *data, DWORD size);
int cpp_os_registry_set_app_key(const char *company, const char *app);
int cpp_os_registry_read_string_nodefault(const char *subkey, const char *name, char *out);
void cpp_os_registry_read_string(const char *subkey, const char *name, char *out, const char *default_value);
int cpp_os_registry_write_string(const char *subkey, const char *name, const char *s);
int cpp_os_registry_read_dword(const char *subkey, const char *name, DWORD *out, DWORD default_value);
int cpp_os_registry_write_dword(const char *subkey, const char *name, DWORD value);

int cpp_cd_find_drive(const char *volume);
int cpp_cd_select_drive();
int cpp_cd_set_root(int drive);
int cpp_cd_has_level_data();
void cpp_CdCheck();
void cpp_cd_prompt_disc2();

int cpp_build_stamp_check();
void cpp_build_stamp_get_name(char *out, int size);

LineFile *cpp_LineFile_open(const char *name, int size);

// cmdline.cpp's list head is a file static; the unit publishes its address under RUST_FILES.
extern "C" CmdLineParam *const files_cmdline_head;

// ---- The Rust (src/rust/pathfinding/src/files.rs) ---------------------------------------------------------------------

enum {
    FF_PACKFILE_INIT, FF_PACKFILE_RELEASE_STRING_POOL, FF_PACKFILE_LOOKUP_INSERT, FF_PACKFILE_CHECK_HEADER,
    FF_PACKFILE_READ_DIRECTORY, FF_PACKFILE_HASH, FF_PACKFILE_ASSIGN_OFFSETS, FF_PACKFILE_ALLOC_DIRECTORY,
    FF_PACKFILE_LOAD_CD, FF_PACKFILE_LOAD_HDD, FF_PACKFILE_ADD, FF_PACKFILE_FIND_PACKFILE, FF_PACKFILE_FIND,
    FF_PACKFILE_FOPEN, FF_PACKFILE_FCLOSE, FF_PACKFILE_FSEEK, FF_PACKFILE_FREAD, FF_PACKFILE_FSTATUS,
    FF_PACKFILE_READ_WHOLE_FILE, FF_PACKFILE_FIND_IN_PACKFILE,
    FF_CRC_INIT_TABLE, FF_CRC_INIT, FF_CRC_UPDATE, FF_CRC_GET,
    FF_SP_INIT, FF_SP_ALLOCATE, FF_SP_RESET, FF_SP_RELEASE, FF_SP_GETLENGTH, FF_SP_ADD, FF_SP_ADDUNIQUE, FF_SP_ADDQUOTED,
    FF_SP_ADDUNIQUEQUOTED, FF_SP_SETLENGTH,
    FF_CMDLINE_INIT, FF_CMDLINE_FREE, FF_CMDLINE_PARSE, FF_CMDLINE_SPLIT, FF_CMDLINE_MATCH_PARAMS,
    FF_CMDLINE_TAKE_ARGUMENT, FF_CMDLINE_CHECK_UNKNOWN, FF_CLP_FREE_ARG, FF_CLP_FOUND, FF_CLP_GET_ARG_INT,
    FF_REG_WRITE, FF_REG_RESOLVE_KEY, FF_REG_HKEY_FROM_STRING, FF_REG_READ, FF_REG_SET_APP_KEY,
    FF_REG_READ_STRING_NODEFAULT, FF_REG_READ_STRING, FF_REG_WRITE_STRING, FF_REG_READ_DWORD, FF_REG_WRITE_DWORD,
    FF_CD_FIND_DRIVE, FF_CD_SELECT_DRIVE, FF_CD_SET_ROOT, FF_CD_HAS_LEVEL_DATA, FF_CDCHECK, FF_CD_PROMPT_DISC2,
    FF_BUILD_STAMP_CHECK, FF_BUILD_STAMP_GET_NAME,
    FF_LF_OPEN_READ, FF_LF_OPEN_WRITE, FF_LF_DETECT_EOL, FF_LF_FILL_BUFFER, FF_LF_CLOSE, FF_LF_READ_LINE, FF_LF_WRITE,
    FF_LF_FLUSH, FF_LINEFILE_OPEN,
    FF_COUNT,
    // Event slots after the functions (counted by the Rust): the original's undefined behaviour the Rust cannot copy.
    FE_NAME60 = FF_COUNT,   // a 60-byte packfile directory name without a terminator (the C++ reads past it)
    FE_OVERFLOW,            // a fixed buffer of the original would overflow (a path, the command line, a key name)
    FE_MSG_OVERFLOW,        // a dropped message would overflow its 256-byte buffer (cmdline_take_argument)
    FE_COUNT
};

extern "C" {
extern unsigned long long rs_files_counters[FE_COUNT];
// Set before the first call by the planted-fault build (--define FILES_PLANT_FAULT): the Rust's packfile_fread
// changes one byte of every read of a .tbl entry (the acceptance's negative control for FileTrace; notes).
extern int rs_files_plant_fault;

void rs_files_packfile_init();
void rs_files_packfile_release_string_pool();
void rs_files_packfile_lookup_insert(PackfileEntry *entry);
int rs_files_packfile_check_header(Packfile *pf, packfile_header *header);
int rs_files_packfile_read_directory(Packfile *pf, ubyte *sector, int num, int *index);
int rs_files_packfile_hash(const char *name);
void rs_files_packfile_assign_offsets(Packfile *pf, int first_sector);
int rs_files_packfile_alloc_directory(Packfile *pf);
int rs_files_packfile_load_cd(Packfile *pf);
int rs_files_packfile_load_hdd(Packfile *pf);
int rs_files_packfile_add(const char *name);
Packfile *rs_files_packfile_find_packfile(const char *name);
PackfileEntry *rs_files_packfile_find(const char *name);
int rs_files_packfile_fopen(PackfileEntry *entry);
void rs_files_packfile_fclose(PackfileEntry *entry);
int rs_files_packfile_fseek(PackfileEntry *entry, int offset, int origin);
int rs_files_packfile_fread(void *buf, int size, int count, PackfileEntry *entry, int unused);
int rs_files_packfile_fstatus(PackfileEntry *entry);
int rs_files_packfile_read_whole_file(char *buf, int size, const char *name);
int rs_files_packfile_find_in_packfile(const char *vpp, const char *name, int *size, int *offset);

void rs_files_crc_init_table(Crc32 *c);
void rs_files_crc_init(Crc32 *c);
unsigned int rs_files_crc_update(Crc32 *c, const void *buf, int len);
unsigned int rs_files_crc_get(Crc32 *c);

void rs_files_sp_init(StringPool *sp, char *pool, int max_length, bool allocated);
void rs_files_sp_allocate(StringPool *sp, int max_length);
void rs_files_sp_reset(StringPool *sp);
void rs_files_sp_release(StringPool *sp);
int rs_files_sp_get_length(StringPool *sp);
char *rs_files_sp_add(StringPool *sp, const char *s);
const char *rs_files_sp_add_unique(StringPool *sp, const char *s);
char *rs_files_sp_add_quoted(StringPool *sp, TextFile *tf);
const char *rs_files_sp_add_unique_quoted(StringPool *sp, TextFile *tf);
void rs_files_sp_set_length(StringPool *sp, unsigned int length);

void rs_files_cmdline_init(bool check_unknown, int unused);
void rs_files_cmdline_free();
void rs_files_cmdline_parse(char *cmd_line, bool check_unknown, bool skip_first);
void rs_files_cmdline_split(char *cmd_line, bool skip_first);
void rs_files_cmdline_match_params();
void rs_files_cmdline_take_argument(CmdLineParam *param, int index);
void rs_files_cmdline_check_unknown(char *cmd_line);
void rs_files_clp_free_arg(CmdLineParam *p);
bool rs_files_clp_found(CmdLineParam *p);
int rs_files_clp_get_arg_int(CmdLineParam *p);

int rs_files_reg_write(const char *subkey, const char *name, DWORD type, const void *data, DWORD size);
HKEY rs_files_reg_resolve_key(char *out_path, const char *subkey);
HKEY rs_files_reg_hkey_from_string(const char *s);
int rs_files_reg_read(const char *subkey, const char *name, void *data, DWORD size);
int rs_files_reg_set_app_key(const char *company, const char *app);
int rs_files_reg_read_string_nodefault(const char *subkey, const char *name, char *out);
void rs_files_reg_read_string(const char *subkey, const char *name, char *out, const char *default_value);
int rs_files_reg_write_string(const char *subkey, const char *name, const char *s);
int rs_files_reg_read_dword(const char *subkey, const char *name, DWORD *out, DWORD default_value);
int rs_files_reg_write_dword(const char *subkey, const char *name, DWORD value);

int rs_files_cd_find_drive(const char *volume);
int rs_files_cd_select_drive();
int rs_files_cd_set_root(int drive);
int rs_files_cd_has_level_data();
void rs_files_cd_check();
void rs_files_cd_prompt_disc2();

int rs_files_build_stamp_check();
void rs_files_build_stamp_get_name(char *out, int size);

int rs_files_lf_open_read(LineFile *f, const char *name, int size);
int rs_files_lf_open_write(LineFile *f, const char *name, bool append, int size);
int rs_files_lf_detect_eol(LineFile *f);
int rs_files_lf_fill_buffer(LineFile *f);
void rs_files_lf_close(LineFile *f);
char *rs_files_lf_read_line(LineFile *f, char *buf, int size);
int rs_files_lf_write(LineFile *f, const char *s);
void rs_files_lf_flush(LineFile *f);
LineFile *rs_files_linefile_open(const char *name, int size);

// ---- The world calls (modern/rust_files.cpp) ---------------------------------------------------------------------------

FILE *files_w_fopen(const char *path, const char *mode);
int files_w_fclose(FILE *fp);
size_t files_w_fread(void *buf, size_t size, size_t count, FILE *fp);
size_t files_w_fwrite(const void *buf, size_t size, size_t count, FILE *fp);
int files_w_fseek(FILE *fp, long offset, int origin);
int files_w_setvbuf(FILE *fp, char *buf, int mode, size_t size);
int files_w_fflush(FILE *fp);
int files_w_printf(const char *fmt, ...);
int files_w_timer_get(int scale);
time_t files_w_time(time_t *t);
char *files_w_GetCommandLineA();
int files_w_atexit(void (*fn)());
void *files_w_new_chars(size_t n);
void files_w_delete_chars(void *p, int array_form);
LineFile *files_w_linefile_new();
void files_w_linefile_delete(LineFile *f);
void *files_w_allocate_in_commonblock(int size);
void files_w_deallocate_from_commonblock(void *p);
LONG files_w_RegOpenKeyExA(HKEY h, LPCSTR sub, DWORD opt, REGSAM sam, PHKEY out);
LONG files_w_RegCreateKeyExA(HKEY h, LPCSTR sub, DWORD res, LPSTR cls, DWORD opt, REGSAM sam, LPSECURITY_ATTRIBUTES sa,
                             PHKEY out, LPDWORD disp);
LONG files_w_RegQueryValueExA(HKEY h, LPCSTR name, LPDWORD reserved, LPDWORD type, LPBYTE data, LPDWORD cb);
LONG files_w_RegSetValueExA(HKEY h, LPCSTR name, DWORD reserved, DWORD type, const BYTE *data, DWORD cb);
LONG files_w_RegCloseKey(HKEY h);
DWORD files_w_GetCurrentDirectoryA(DWORD n, LPSTR buf);
BOOL files_w_SetCurrentDirectoryA(LPCSTR path);
UINT files_w_GetDriveTypeA(LPCSTR root);
BOOL files_w_GetVolumeInformationA(LPCSTR root, LPSTR label, DWORD n, LPDWORD serial, LPDWORD maxlen, LPDWORD flags,
                                   LPSTR fs, DWORD fsn);
intptr_t files_w_findfirst(const char *path, void *fd);
int files_w_findclose(intptr_t h);
int files_w_MessageBoxA(HWND w, LPCSTR text, LPCSTR caption, UINT type);
void files_w_exit(int code);
void files_w_os_poll();
void files_w_timer_wait(int ms);
int files_w_key_inkey();
void files_w_gr_get_string_size(int *w, int *h, const char *text, int len, int font);
int files_w_gr_screen_width();
int files_w_gr_screen_height();
void files_w_gr_clear();
void files_w_ui_draw_text_box(int x, int y, int w, int h);
void files_w_gr_string(int x, int y, const char *text, int len);
void files_w_gr_flip();
void files_w_debug_error(const char *file, int line, const char *msg);

// ---- Calls into other units (no outside state of their own that the check needs to replay) ------------------------------

void files_cb_file_get_filename(char *out, const char *path);
void files_cb_file_set_cd_root(const char *path);
char *files_cb_file_get_full_dir(int path_id, char *out);
int files_cb_parse_string(TextFile *tf, char *dest, int size, char open_quote, char close_quote);
} // extern "C"

// The units' `new` in --rust-check (#define new new (files_rec_tag)): the allocation is a world call, recorded so the
// Rust's replay gets the C++'s block. delete is not recorded (notes: the Rust's frees are not compared).
struct files_rec_tag_t {
    int unused;
};
extern const files_rec_tag_t files_rec_tag;
void *operator new(size_t n, const files_rec_tag_t &);
void *operator new[](size_t n, const files_rec_tag_t &);

// The size of the _finddata_t the C++ passes (the Rust passes a buffer at least this large).
#define FILES_FINDDATA_SIZE 600

// ---- Layouts the Rust mirrors (64-bit) ---------------------------------------------------------------------------------

#ifdef _WIN64
static_assert(sizeof(PackfileEntry) == 48 && offsetof(PackfileEntry, name) == 8 && offsetof(PackfileEntry, sector) == 16 &&
                  offsetof(PackfileEntry, size) == 20 && offsetof(PackfileEntry, packfile) == 24 &&
                  offsetof(PackfileEntry, hdd_file) == 32 && offsetof(PackfileEntry, cd_file) == 40,
              "PackfileEntry layout (files.rs)");
static_assert(sizeof(Packfile) == 64 && offsetof(Packfile, flags) == 32 && offsetof(Packfile, _unk24) == 36 &&
                  offsetof(Packfile, num_files) == 40 && offsetof(Packfile, entries) == 48 && offsetof(Packfile, file_size) == 56,
              "Packfile layout (files.rs)");
static_assert(sizeof(PackfileLookup) == 16 && offsetof(PackfileLookup, entry) == 8, "PackfileLookup layout (files.rs)");
static_assert(sizeof(packfile_header) == 16, "packfile_header layout (files.rs)");
static_assert(sizeof(StringPool) == 24 && offsetof(StringPool, allocated) == 8 && offsetof(StringPool, max_length) == 12 &&
                  offsetof(StringPool, length) == 16 && offsetof(StringPool, count) == 20,
              "StringPool layout (files.rs)");
static_assert(sizeof(CmdLineParam) == 48 && offsetof(CmdLineParam, name) == 16 && offsetof(CmdLineParam, help) == 24 &&
                  offsetof(CmdLineParam, arg) == 32 && offsetof(CmdLineParam, name_found) == 40 &&
                  offsetof(CmdLineParam, has_argument) == 41,
              "CmdLineParam layout (files.rs)");
static_assert(sizeof(CmdArg) == 16 && offsetof(CmdArg, is_done) == 8, "CmdArg layout (files.rs)");
static_assert(sizeof(LineFile) == 48 && offsetof(LineFile, buffer) == 8 && offsetof(LineFile, end) == 16 &&
                  offsetof(LineFile, cur) == 24 && offsetof(LineFile, count) == 32 && offsetof(LineFile, buffer_size) == 36 &&
                  offsetof(LineFile, flags) == 40,
              "LineFile layout (files.rs)");
static_assert(sizeof(Crc32) == 4, "Crc32 layout (files.rs)");
#endif

#endif // RUST_FILES
#endif // ENGINE_RUST_FILES_RUST_H
