// The Rust port, round 4 (docs/future/rust-port.md, 2026-12-15): the glue of the module skeleton (vsdk/skeleton.cpp and
// vsdk/character.cpp) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_SKELETON. Not original code.
// Notes: src/rust/notes/skeleton.md.
//
// With RUST_SKELETON the two units' 48 ported functions keep their C++ bodies as members cpp_<name> of the reference
// classes (free functions: cpp_<name>; skeleton::read keeps its name in skeleton_sk_cpp), see
// engine/rust/skeleton_rust.h. This file defines the public names.
//
// --rust: each public name forwards to the Rust export rs_skeleton_<name> (src/rust/pathfinding/src/skeleton.rs).
//
// --rust-check: an outermost call of a compared function (28) saves what it can write (the snapshot: the record it
// writes, the out-parameters, the FileReader of a memory-mode read, the skeleton globals, the mesh slot table), runs the
// Rust, writes the saved state back, runs the C++ (the game goes on with the C++ state and result), and compares results
// and state (floats by bits, NaNs equal). A call made while a comparison runs goes to the C++ body (the depth guard).
// Trace-only (the C++ alone, 20): everything that allocates or frees (the unit's new / delete), loads or replaces bitmaps,
// reads through a file-mode FileReader or a whole file (vim_read, vim_load_file, skeleton::read), writes a file or the
// memory report, or loads meshes (load_shadow and its callers). A FileReader read in file mode moves the file, so the
// three reader functions are compared only when the reader is in memory mode (the preload index: most skeletons), and
// run the C++ alone otherwise.
//
// The trigger setters store a name from ca_string_pool.AddUnique: the Rust side adds it, the C++ side finds it (AddUnique
// returns the existing copy), so the pool ends as after the C++ alone and the stored pointers compare equal.
//
// Sampling: get_root_velocity (62.7 million calls over the 56 survey runs, reach.md; character_instance calls it inside
// its own comparisons) compares its first 2,000 outermost calls, then one in [Debug] RustSkeletonRootVelocityEvery
// (default 64); every other compared function every [Debug] RustSkeletonCheckEvery-th call (default 1). Read at the first
// frame. No ported function draws random numbers.
#if defined(RUST_SKELETON) && !defined(RUST_SKELETON_RETIRED)   // --retire: the whole file is empty (round 15; src/rust/pathfinding/src/rewire/skeleton.rs)

#include <string.h>
#include <stdio.h>
#include "vsdk/ca/skeleton.h"
#include "vsdk/ca/character.h"
#include "vsdk/vfile/file.h"
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/memory.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/console.h"
#include "vsdk/os/stringpool.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/rust/skeleton_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"

#define SKELETON_CPP_PATH "D:\\projects\\Summoner\\pccode\\vsdk\\ca\\skeleton.cpp"
#define CHARACTER_CPP_PATH "D:\\projects\\Summoner\\pccode\\vsdk\\ca\\character.cpp"

// skeleton.cpp's .bss (no header declares them).
extern int vim_saved_bitmaps[20];
extern int vim_saved_bitmap_count;

// ---- The shims: the Rust's way to the C++ outside the ported functions --------------------------------------------------

extern "C" {
#ifndef RUST_SKELETON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int skeleton_cb_rd_int(FileReader *r) { return r->read_int(); }
float skeleton_cb_rd_float(FileReader *r) { return r->read_float(); }
short skeleton_cb_rd_int16(FileReader *r) { return r->read_int16(); }
ushort skeleton_cb_rd_uint16(FileReader *r) { return r->read_uint16(); }
signed char skeleton_cb_rd_int8(FileReader *r) { return r->read_int8(); }
ubyte skeleton_cb_rd_uint8(FileReader *r) { return r->read_uint8(); }
void skeleton_cb_rd_vector(FileReader *r, vector3 *out) { r->read_vector(out); }
void skeleton_cb_rd_quaternion(FileReader *r, quaternion *out) { r->read_quaternion(out); }
int skeleton_cb_rd_bytes(FileReader *r, void *buf, int len) { return r->read(buf, len); }
void skeleton_cb_rd_string(FileReader *r, char *buf, int max) { r->read_string(buf, max); }
int skeleton_cb_rd_seek(FileReader *r, int offset, int origin) { return r->seek(offset, origin); }
int skeleton_cb_rd_tell(FileReader *r) { return r->tell(); }
int skeleton_cb_rd_eof(FileReader *r) { return r->eof(); }
int skeleton_cb_rd_error(FileReader *r) { return r->error(); }
void skeleton_cb_f_write_int(File *f, int v) { f->write_int(v); }
void skeleton_cb_f_write_uint16(File *f, ushort v) { f->write_uint16(v); }
void skeleton_cb_f_write_vector(File *f, const vector3 *v) { f->write_vector(v); }
void skeleton_cb_f_write_float(File *f, float v) { f->write_float(v); }
void skeleton_cb_f_write(File *f, const void *buf, int len) { f->write(buf, len); }
void skeleton_cb_f_write_string_z(File *f, const char *s) { f->write_string_z(s); }
const char *skeleton_cb_bm_get_filename(int bm) { return bm_get_filename(bm); }
int skeleton_cb_bm_load(const char *name, int path_id, int arg) { return bm_load(name, path_id, arg); }
int skeleton_cb_bm_replace_file(int bm, const char *name, int path_id) { return bm_replace_file(bm, name, path_id); }
const char *skeleton_cb_add_unique(const char *s) { return ca_string_pool.AddUnique(s); }
void skeleton_cb_pool_allocate(int n) { ca_string_pool.Allocate(n); }
void skeleton_cb_pool_release() { ca_string_pool.Release(); }
#endif
int skeleton_cb_is_mempool_active() { return is_mempool_active(); }
#ifndef RUST_SKELETON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void skeleton_cb_set_current_mempool(Mempool *p) { set_current_mempool(p); }
#endif
void skeleton_cb_mempool_reset(Mempool *p) { p->ResetOffset(); }
// The units' own new / delete expressions (scalar delete of the arrays, as the original).
vim *skeleton_cb_new_vim() { return new vim; }
void skeleton_cb_delete_vim(vim *p) { delete p; }
ubyte *skeleton_cb_new_bytes(int n) { return new ubyte[n]; }
void skeleton_cb_delete_bytes(ubyte *p) { delete p; }
anim_track *skeleton_cb_new_tracks(int n) { return new anim_track[n]; }
anim_rot_key *skeleton_cb_new_rot_keys(int n) { return new anim_rot_key[n]; }
anim_pos_key *skeleton_cb_new_pos_keys(int n) { return new anim_pos_key[n]; }
int *skeleton_cb_new_ints(int n) { return new int[n]; }
skeleton_morph *skeleton_cb_new_morphs(int n) { return new skeleton_morph[n]; }
anim_vec_key *skeleton_cb_new_vec_keys(int n) { return new anim_vec_key[n]; }
void skeleton_cb_delete_skeleton(skeleton *s) { delete s; }
#ifndef RUST_SKELETON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void skeleton_cb_progress() { progress_update(0); }
#endif
void skeleton_cb_print_morph_warning(const char *name) { printf("FILE ISN'T MVFREDUCED AND HAS MORPHING!!! %s\n", name); }
void skeleton_cb_print_attempt(const char *buf) { printf("ATTEMPTING TO LOAD : %s\n", buf); }
void skeleton_cb_print_shadow(int loaded)
{
    if (loaded)
        printf("SHADOW LOADED!\n");
    else
        printf("SHADOW FAILED TO LOAD!\n");
}
void skeleton_cb_print_reloading(const char *name) { printf("RE-LOADING bitmaps for : %s\n", name); }
void skeleton_cb_error_skeleton_memory() { VSDK_ERROR(SKELETON_CPP_PATH, 692, "Skeletons using too much memory"); }
void skeleton_cb_error_no_character_room(const char *name)
{
    sprintf(string_buffer, "Error loading character %s.  No more base character room.\n"
            "Please up the MAX_BASE_CHARACTERS constant.", name);
    VSDK_ERROR(CHARACTER_CPP_PATH, 470, string_buffer);
}
void skeleton_cb_error_cannot_load(const char *name)
{
    sprintf(string_buffer, "Couldn't load character %s in charanim.tbl file.", name);
    VSDK_ERROR(CHARACTER_CPP_PATH, 1278, string_buffer);
}
#ifndef RUST_SKELETON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void skeleton_cb_q_normalize(quaternion *q) { q->normalize(); }
void skeleton_cb_q_to_matrix_b(const quaternion *q, matrix *out) { q->to_matrix_b(out); }
void skeleton_cb_q_slerp(quaternion *out, const quaternion *a, const quaternion *b, float t) { quaternion_slerp(out, a, b, t); }
#endif
void skeleton_cb_track_init_tangents(anim_track *t, int loop) { t->init_tangents(loop != 0); }
#ifndef RUST_SKELETON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int skeleton_cb_charinfo_find_by_name(const char *name) { return charinfo_find_by_name(name); }
#endif
int skeleton_cb_charinfo_flags(int index) { return char_infos[index].flags; }
#ifndef RUST_SKELETON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void skeleton_cb_file_strip_ext(char *out, const char *name) { file_strip_ext(out, name); }
#endif
void skeleton_cb_mem_indent() { mem_report_indent(); }
void skeleton_cb_mem_unindent() { mem_report_unindent(); }
void skeleton_cb_mem_line_empty(const char *label) { mem_report_line(label, ""); }
void skeleton_cb_mem_line_int(const char *label, int v) { mem_report_line(label, "%d", v); }
#ifndef RUST_SKELETON_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
vim *skeleton_cb_vim_load(const char *name, int arg) { return vim_load(name, arg); }
void skeleton_cb_vim_reload_bitmaps(const char *name, vim *mesh) { vim_reload_bitmaps(name, mesh); }
#endif
}

// ---- The function table (the order of rs_skeleton_counters) ------------------------------------------------------------

enum {
    F_UI_STUB, F_VIM_ALLOC, F_VIM_FREE, F_VIM_WRITE_HEADER, F_VIM_READ_HEADER, F_VIM_READ, F_VIM_LOAD_FILE,
    F_VIM_COPY_BITMAPS, F_VIM_SAVE_BITMAPS, F_VIM_RESTORE_BITMAPS, F_VIM_FIND_TAG, F_VIM_GET_TAG_TRANSFORM,
    F_VIM_BITMAPS_LOADED, F_GET_ROOT_VELOCITY, F_GET_ROOT_ROTATION, F_READ, F_INIT_GLOBALS, F_CLOSE_GLOBALS,
    F_READ_TAG_RECORD, F_READ_TAG_RECORDS, F_VW_ADD, F_VW_CLEAR_B, F_FREE_SKELETONS, F_FREE_SKELETON, F_LOCK, F_UNLOCK,
    F_ADD_TRIGGER, F_ENSURE_TRIGGER, F_SET_TRIGGER_TIME, F_LOAD_SHADOW, F_FIND_STATE, F_FIND_ACTION, F_FIND_MESH_TAG,
    F_REPORT_MEMORY, F_RELOAD_MESH, F_REPLACE_TEXTURE, F_GET_LOD_INDEX, F_CA_INIT, F_CHARACTER_CLEAR, F_CA_CLOSE,
    F_CHARACTER_UNLOAD, F_FIND_CHARACTER, F_CHARACTER_LOAD, F_CREATE_BASE, F_ALLOC_SLOT, F_CHARACTER_RELEASE,
    F_RELEASE_ALL, F_PRELOAD_FIND, F_COUNT
};
static_assert(F_COUNT == RS_SKELETON_FN_COUNT, "rust_skeleton: function table");
enum { E_ROOT_ROT_UNSET = F_COUNT, E_TRIGGER_SHORT, E_OLD_QUAT_SHORT, E_TEXTURES_RANGE, E_SLOT_FULL, E_LOD_RANGE,
       E_PRELOAD_RANGE, E_READ_FAILED, E_VIM_HEADER_SHORT, E_END };
static_assert(E_END == RS_SKELETON_COUNTERS, "rust_skeleton: event slots");
static const char *const fn_names[F_COUNT] = {
    "ui_stub_ret_543030", "vim_alloc", "vim_free", "vim_write_header", "vim_read_header", "vim_read", "vim_load_file",
    "vim_copy_bitmaps", "vim_save_bitmaps", "vim_restore_bitmaps", "vim_find_tag", "vim_get_tag_transform",
    "vim_bitmaps_loaded", "get_root_velocity", "get_root_rotation", "skeleton_read", "ca_init_globals_2ee4598",
    "ca_close_globals_544a40", "skeleton_read_tag_record", "skeleton_read_tag_records", "vertex_weights_add",
    "vertex_weights_clear_b", "free_skeletons", "free_skeleton", "lock_skeleton_count", "unlock_skeleton_count",
    "add_skeleton_trigger", "ensure_skeleton_trigger", "set_skeleton_trigger_time", "load_shadow",
    "find_state_skeleton", "find_action_skeleton", "find_mesh_tag", "report_memory", "reload_mesh", "replace_texture",
    "get_lod_index", "ca_init", "character_clear", "ca_close", "character_unload", "ca_find_character",
    "character_load", "character_create_base", "ca_preload_alloc_slot", "character_release", "character_release_all",
    "ca_preload_find",
};
// 1 = compared in check mode, 0 = trace-only.
static const unsigned char fn_checked[F_COUNT] = {
    1, 0, 0, 0, 1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1,   // skeleton.cpp
    1, 1, 0, 0, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0, 0, 0, 1, 0, 1, 0,   // character.cpp
    0, 1, 0, 0, 1, 0, 0, 1,
};

RG_COUNTERS(F_COUNT);
RG_MODULE(M, "skeleton", F_COUNT, fn_names, rs_skeleton_counters, fn_checked);
#ifdef RUST_SKELETON_CHECK
static const bool check_build = true;
#else
static const bool check_build = false;
#endif
static int check_every = 1;            // [Debug] RustSkeletonCheckEvery (check mode)
static int root_velocity_every = 64;   // [Debug] RustSkeletonRootVelocityEvery, after the first 2,000

unsigned long long rust_skeleton_differences() { return rg_total_diffs(&M); }
void rust_skeleton_function_counts(int f, unsigned long long *rust, unsigned long long *cpp, unsigned long long *checks,
                                   unsigned long long *diffs)
{
    *rust = rs_skeleton_counters[f];
    *cpp = f < F_COUNT ? cpp_calls[f] : 0;
    *checks = f < F_COUNT ? fn_checks[f] : 0;
    *diffs = f < F_COUNT ? fn_diffs[f] : 0;
}
const char *rust_skeleton_function_name(int f) { return f >= 0 && f < F_COUNT ? fn_names[f] : "?"; }

// ---- The counters' report (both modes) ------------------------------------------------------------------------------------

#ifdef FIXED_BUILD
static const rg_report_fmt report_fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
static void report(const char *when)
{
    char extra[400];
    snprintf(extra, sizeof extra,
             "; events (Rust): get_root_rotation from the never-written quaternion %llu, trigger name read short or "
             "without NUL %llu, old-version rotation key read short %llu, textures index past the array %llu, mesh slot "
             "table full %llu, LOD index outside 0..1 %llu, preload entries past 70 %llu, skeleton read failed %llu, short .vim "
             "header %llu%s",
             rs_skeleton_counters[E_ROOT_ROT_UNSET], rs_skeleton_counters[E_TRIGGER_SHORT],
             rs_skeleton_counters[E_OLD_QUAT_SHORT], rs_skeleton_counters[E_TEXTURES_RANGE],
             rs_skeleton_counters[E_SLOT_FULL], rs_skeleton_counters[E_LOD_RANGE], rs_skeleton_counters[E_PRELOAD_RANGE],
             rs_skeleton_counters[E_READ_FAILED], rs_skeleton_counters[E_VIM_HEADER_SHORT], check_build ? " (get_root_velocity sampled)" : "");
    rg_report(&M, &report_fmt, check_build, when, extra);
}
static void report_at_exit() { report("at exit"); }

void rust_skeleton_frame()
{
    static rg_ticker tick;
    switch (rg_tick(&tick, report_at_exit)) {
    case 1:
        if (check_build) {
            check_every = exp_ini_int("Debug", "RustSkeletonCheckEvery", 1);
            if (check_every < 1)
                check_every = 1;
            root_velocity_every = exp_ini_int("Debug", "RustSkeletonRootVelocityEvery", 64);
            if (root_velocity_every < 1)
                root_velocity_every = 1;
            exp_log("rust skeleton: check mode (--rust-check): every %d. outermost call of the 28 compared functions of "
                    "skeleton.cpp / character.cpp runs the Rust and the C++ (the C++ result is used; get_root_velocity: "
                    "the first 2000, then every %d.); the 20 trace-only functions run the C++ alone",
                    check_every, root_velocity_every);
        } else {
            exp_log("rust skeleton: --rust: the %d ported functions of skeleton.cpp / character.cpp run in Rust", F_COUNT);
        }
        break;
    case 2:
        report("5 s");
        break;
    }
}
#else
void rust_skeleton_frame() {}
#endif // FIXED_BUILD

void rust_skeleton_level_loaded() {}

#define CPP_SK(p) RG_CPP_REF(skeleton_sk_cpp, p)
#define CPP_VW(p) RG_CPP_REF(ca_vertex_weights_sk_cpp, p)
#define CPP_CA(p) RG_CPP_REF(ca_character_sk_cpp, p)

#ifndef RUST_SKELETON_CHECK

// ---- --rust: the Rust alone ---------------------------------------------------------------------------------------------

void ui_stub_ret_543030() { rs_skeleton_ui_stub_ret_543030(); }
vim *vim_alloc() { return rs_skeleton_vim_alloc(); }
void vim_free(vim *mesh) { rs_skeleton_vim_free(mesh); }
int vim_write_header(vim *mesh, File *f) { return rs_skeleton_vim_write_header(mesh, f); }
void vim_read_header(FileReader *r, vim_header *hdr) { rs_skeleton_vim_read_header(r, hdr); }
int vim_read(FileReader *r, vim *mesh, int reload, int bm_arg, vim_header *hdr)
{
    return rs_skeleton_vim_read(r, mesh, reload, bm_arg, hdr);
}
vim *vim_load_file(FileReader *r, int bm_arg) { return rs_skeleton_vim_load_file(r, bm_arg); }
void vim_copy_bitmaps(vim *dst, const vim *src) { rs_skeleton_vim_copy_bitmaps(dst, src); }
void vim_save_bitmaps(const vim *mesh) { rs_skeleton_vim_save_bitmaps(mesh); }
void vim_restore_bitmaps(vim *mesh) { rs_skeleton_vim_restore_bitmaps(mesh); }
int vim_find_tag(vim *mesh, const char *name) { return rs_skeleton_vim_find_tag(mesh, name); }
void vim_get_tag_transform(vim *mesh, int index, vector3 *pos, matrix *orient)
{
    rs_skeleton_vim_get_tag_transform(mesh, index, pos, orient);
}
int vim_bitmaps_loaded(vim *mesh) { return rs_skeleton_vim_bitmaps_loaded(mesh); }
vector3 skeleton::get_root_velocity()
{
    vector3 r;
    rs_skeleton_get_root_velocity(this, &r);
    return r;
}
quaternion skeleton::get_root_rotation(float t)
{
    quaternion r;
    rs_skeleton_get_root_rotation(this, &r, t);
    return r;
}
bool skeleton::read(FileReader *r, const char *name, int path_id) { return rs_skeleton_read(this, r, name, path_id); }
void ca_init_globals_2ee4598() { rs_skeleton_ca_init_globals(); }
void ca_close_globals_544a40() { rs_skeleton_ca_close_globals(); }
int skeleton_read_tag_record(FileReader *r, anim_pos_key *key) { return rs_skeleton_read_tag_record(r, key); }
int skeleton_read_tag_records(FileReader *r, anim_pos_key *keys, unsigned int n)
{
    return rs_skeleton_read_tag_records(r, keys, n);
}
void ca_vertex_weights::add(ubyte bone, ubyte weight) { rs_skeleton_vw_add(this, bone, weight); }
void ca_vertex_weights::clear_b(int a, int b) { rs_skeleton_vw_clear_b(this, a, b); }
void ca_character::free_skeletons() { rs_skeleton_free_skeletons(this); }
void ca_character::free_skeleton(int index) { rs_skeleton_free_skeleton(this, index); }
void ca_character::lock_skeleton_count() { rs_skeleton_lock_skeleton_count(this); }
void ca_character::unlock_skeleton_count() { rs_skeleton_unlock_skeleton_count(this); }
void ca_character::add_skeleton_trigger(int anim, const char *name, float frame)
{
    rs_skeleton_add_skeleton_trigger(this, anim, name, frame);
}
void ca_character::ensure_skeleton_trigger(int anim, const char *name, float frame)
{
    rs_skeleton_ensure_skeleton_trigger(this, anim, name, frame);
}
void ca_character::set_skeleton_trigger_time(int anim, const char *name, float frame)
{
    rs_skeleton_set_skeleton_trigger_time(this, anim, name, frame);
}
bool ca_character::load_shadow(const char *name, ca_mesh *m) { return rs_skeleton_load_shadow(this, name, m); }
int ca_character::find_state_skeleton(const char *name) { return rs_skeleton_find_state_skeleton(this, name); }
int ca_character::find_action_skeleton(const char *name) { return rs_skeleton_find_action_skeleton(this, name); }
int ca_character::find_mesh_tag(const char *name) { return rs_skeleton_find_mesh_tag(this, name); }
int ca_character::report_memory() { return rs_skeleton_report_memory(this); }
void ca_character::reload_mesh(int lod) { rs_skeleton_reload_mesh(this, lod); }
void ca_character::replace_texture(int index, const char *file) { rs_skeleton_replace_texture(this, index, file); }
int ca_character::get_lod_index() { return rs_skeleton_get_lod_index(this); }
void ca_init(int pool_size) { rs_skeleton_ca_init(pool_size); }
void character_clear(ca_character *c) { rs_skeleton_character_clear(c); }
void ca_close() { rs_skeleton_ca_close(); }
void character_unload(ca_character *c) { rs_skeleton_character_unload(c); }
ca_character *ca_find_character(const char *name) { return rs_skeleton_ca_find_character(name); }
ca_character *character_load(const char *const *names, int num_names, bool keep_loaded, int unused,
                             Mempool *model_pool, Mempool *char_pool)
{
    return rs_skeleton_character_load(names, num_names, keep_loaded, unused, model_pool, char_pool);
}
ca_character *character_create_base(const char *const *names, int num_names, Mempool *model_pool, Mempool *char_pool)
{
    return rs_skeleton_character_create_base(names, num_names, model_pool, char_pool);
}
ca_mesh *ca_preload_alloc_slot() { return rs_skeleton_ca_preload_alloc_slot(); }
void character_release(ca_character *c) { rs_skeleton_character_release(c); }
void character_release_all() { rs_skeleton_character_release_all(); }
int ca_preload_find(const char *name, int *offset, int *size) { return rs_skeleton_ca_preload_find(name, offset, size); }

#else // RUST_SKELETON_CHECK

// ---- --rust-check: both sides ---------------------------------------------------------------------------------------------

static rg_snapshot snap;
static unsigned long long seen[F_COUNT];

// True when this call is compared (outermost, and in the sample); otherwise the caller runs the C++ alone (counted).
static bool compare_now(int f)
{
    if (M.depth) {
        M.cpp[f]++;
        return false;
    }
    unsigned long long n = seen[f]++;
    bool take = f == F_GET_ROOT_VELOCITY ? (n < 2000 || n % (unsigned long long)root_velocity_every == 0)
                                         : (check_every <= 1 || n % (unsigned long long)check_every == 0);
    if (!take) {
        M.cpp[f]++;
        return false;
    }
    return true;
}
// A reader in file mode (mode 0) moves its file: those calls run the C++ alone.
static bool memory_reader(const FileReader *r) { return r && r->mode != 0; }
static void snap_globals()
{
    RG_SNAP_VAR(&snap, skeleton_count);
    RG_SNAP_VAR(&snap, skeleton_count_limit);
    RG_SNAP_VAR(&snap, skeleton_mem_used);
    RG_SNAP_VAR(&snap, skeleton_mem_peak);
    RG_SNAP_VAR(&snap, skeleton_mem_limit);
    RG_SNAP_VAR(&snap, vim_saved_bitmaps);
    RG_SNAP_VAR(&snap, vim_saved_bitmap_count);
}
// The textures array of a mesh with n entries (past the six when n is larger: the C++ writes there too).
static void snap_textures(vim *mesh, int n)
{
    rg_snap_add(&snap, "vim", mesh, sizeof *mesh);
    if (n > 6)
        rg_snap_add(&snap, "textures past 6", mesh->textures, (size_t)n * sizeof(int));
}
#define BEGIN(F)                                                                                                       \
    rg_check k;                                                                                                        \
    rg_begin(&k, &M, F);                                                                                               \
    rg_snap_clear(&snap)
#define SAVE() rg_snap_save(&snap)
#define MID(F)                                                                                                         \
    do {                                                                                                               \
        rg_snap_mid(&snap);                                                                                            \
        M.cpp[F]++;                                                                                                    \
    } while (0)
#define END()                                                                                                          \
    do {                                                                                                               \
        rg_snap_compare(&snap, &k, true);                                                                              \
        if (rg_end(&k))                                                                                                \
            rg_log_diff(&k, "compared calls):%s", k.why);                                                              \
    } while (0)
#define CK_V3(what, a, b) rg_ck_floats(&k, what, (const float *)&(a), (const float *)&(b), 3)
#define CK_Q(what, a, b) rg_ck_floats(&k, what, (const float *)&(a), (const float *)&(b), 4)

// ---- skeleton.cpp

void ui_stub_ret_543030()
{
    if (!compare_now(F_UI_STUB)) {
        cpp_ui_stub_ret_543030();
        return;
    }
    BEGIN(F_UI_STUB);
    snap_globals();
    SAVE();
    rs_skeleton_ui_stub_ret_543030();
    MID(F_UI_STUB);
    cpp_ui_stub_ret_543030();
    END();
}
vim *vim_alloc() { RG_TRACE_ONLY(&M, F_VIM_ALLOC, cpp_vim_alloc()); }
void vim_free(vim *mesh) { RG_TRACE_ONLY(&M, F_VIM_FREE, cpp_vim_free(mesh)); }
int vim_write_header(vim *mesh, File *f) { RG_TRACE_ONLY(&M, F_VIM_WRITE_HEADER, cpp_vim_write_header(mesh, f)); }
void vim_read_header(FileReader *r, vim_header *hdr)
{
    if (!memory_reader(r)) {
        M.cpp[F_VIM_READ_HEADER]++;
        cpp_vim_read_header(r, hdr);
        return;
    }
    if (!compare_now(F_VIM_READ_HEADER)) {
        cpp_vim_read_header(r, hdr);
        return;
    }
    BEGIN(F_VIM_READ_HEADER);
    rg_snap_add(&snap, "reader", r, sizeof *r);
    rg_snap_add(&snap, "hdr", hdr, sizeof *hdr);
    SAVE();
    rs_skeleton_vim_read_header(r, hdr);
    MID(F_VIM_READ_HEADER);
    cpp_vim_read_header(r, hdr);
    END();
}
int vim_read(FileReader *r, vim *mesh, int reload, int bm_arg, vim_header *hdr)
{
    RG_TRACE_ONLY(&M, F_VIM_READ, cpp_vim_read(r, mesh, reload, bm_arg, hdr));
}
vim *vim_load_file(FileReader *r, int bm_arg) { RG_TRACE_ONLY(&M, F_VIM_LOAD_FILE, cpp_vim_load_file(r, bm_arg)); }
void vim_copy_bitmaps(vim *dst, const vim *src)
{
    if (!compare_now(F_VIM_COPY_BITMAPS)) {
        cpp_vim_copy_bitmaps(dst, src);
        return;
    }
    BEGIN(F_VIM_COPY_BITMAPS);
    snap_textures(dst, src->num_textures);
    SAVE();
    rs_skeleton_vim_copy_bitmaps(dst, src);
    MID(F_VIM_COPY_BITMAPS);
    cpp_vim_copy_bitmaps(dst, src);
    END();
}
void vim_save_bitmaps(const vim *mesh)
{
    if (!compare_now(F_VIM_SAVE_BITMAPS)) {
        cpp_vim_save_bitmaps(mesh);
        return;
    }
    BEGIN(F_VIM_SAVE_BITMAPS);
    snap_globals();
    if (mesh->num_textures > 20)
        rg_snap_add(&snap, "saved past 20", vim_saved_bitmaps, (size_t)mesh->num_textures * sizeof(int));
    SAVE();
    rs_skeleton_vim_save_bitmaps(mesh);
    MID(F_VIM_SAVE_BITMAPS);
    cpp_vim_save_bitmaps(mesh);
    END();
}
void vim_restore_bitmaps(vim *mesh)
{
    if (!compare_now(F_VIM_RESTORE_BITMAPS)) {
        cpp_vim_restore_bitmaps(mesh);
        return;
    }
    BEGIN(F_VIM_RESTORE_BITMAPS);
    snap_textures(mesh, vim_saved_bitmap_count);
    SAVE();
    rs_skeleton_vim_restore_bitmaps(mesh);
    MID(F_VIM_RESTORE_BITMAPS);
    cpp_vim_restore_bitmaps(mesh);
    END();
}
int vim_find_tag(vim *mesh, const char *name)
{
    if (!compare_now(F_VIM_FIND_TAG))
        return cpp_vim_find_tag(mesh, name);
    BEGIN(F_VIM_FIND_TAG);
    SAVE();
    int r = rs_skeleton_vim_find_tag(mesh, name);
    MID(F_VIM_FIND_TAG);
    int c = cpp_vim_find_tag(mesh, name);
    rg_ck_i(&k, "result", r, c);
    END();
    return c;
}
void vim_get_tag_transform(vim *mesh, int index, vector3 *pos, matrix *orient)
{
    if (!compare_now(F_VIM_GET_TAG_TRANSFORM)) {
        cpp_vim_get_tag_transform(mesh, index, pos, orient);
        return;
    }
    BEGIN(F_VIM_GET_TAG_TRANSFORM);
    rg_snap_add(&snap, "pos", pos, sizeof *pos);
    rg_snap_add(&snap, "orient", orient, sizeof *orient);
    SAVE();
    rs_skeleton_vim_get_tag_transform(mesh, index, pos, orient);
    MID(F_VIM_GET_TAG_TRANSFORM);
    cpp_vim_get_tag_transform(mesh, index, pos, orient);
    END();
}
int vim_bitmaps_loaded(vim *mesh)
{
    if (!compare_now(F_VIM_BITMAPS_LOADED))
        return cpp_vim_bitmaps_loaded(mesh);
    BEGIN(F_VIM_BITMAPS_LOADED);
    SAVE();
    int r = rs_skeleton_vim_bitmaps_loaded(mesh);
    MID(F_VIM_BITMAPS_LOADED);
    int c = cpp_vim_bitmaps_loaded(mesh);
    rg_ck_i(&k, "result", r, c);
    END();
    return c;
}
vector3 skeleton::get_root_velocity()
{
    if (!compare_now(F_GET_ROOT_VELOCITY))
        return CPP_SK(this)->cpp_get_root_velocity();
    BEGIN(F_GET_ROOT_VELOCITY);
    SAVE();
    vector3 r;
    rs_skeleton_get_root_velocity(this, &r);
    MID(F_GET_ROOT_VELOCITY);
    vector3 c = CPP_SK(this)->cpp_get_root_velocity();
    CK_V3("result", r, c);
    END();
    return c;
}
quaternion skeleton::get_root_rotation(float t)
{
    if (!compare_now(F_GET_ROOT_ROTATION))
        return CPP_SK(this)->cpp_get_root_rotation(t);
    BEGIN(F_GET_ROOT_ROTATION);
    SAVE();
    quaternion r;
    rs_skeleton_get_root_rotation(this, &r, t);
    MID(F_GET_ROOT_ROTATION);
    quaternion c = CPP_SK(this)->cpp_get_root_rotation(t);
    CK_Q("result", r, c);
    END();
    return c;
}
bool skeleton::read(FileReader *r, const char *name, int path_id)
{
    RG_TRACE_ONLY(&M, F_READ, CPP_SK(this)->read(r, name, path_id));
}
void ca_init_globals_2ee4598()
{
    if (!compare_now(F_INIT_GLOBALS)) {
        cpp_ca_init_globals_2ee4598();
        return;
    }
    BEGIN(F_INIT_GLOBALS);
    snap_globals();
    SAVE();
    rs_skeleton_ca_init_globals();
    MID(F_INIT_GLOBALS);
    cpp_ca_init_globals_2ee4598();
    END();
}
void ca_close_globals_544a40()
{
    if (!compare_now(F_CLOSE_GLOBALS)) {
        cpp_ca_close_globals_544a40();
        return;
    }
    BEGIN(F_CLOSE_GLOBALS);
    snap_globals();
    SAVE();
    rs_skeleton_ca_close_globals();
    MID(F_CLOSE_GLOBALS);
    cpp_ca_close_globals_544a40();
    END();
}
int skeleton_read_tag_record(FileReader *r, anim_pos_key *key)
{
    if (!memory_reader(r))
        RG_TRACE_ONLY(&M, F_READ_TAG_RECORD, cpp_skeleton_read_tag_record(r, key));
    if (!compare_now(F_READ_TAG_RECORD))
        return cpp_skeleton_read_tag_record(r, key);
    BEGIN(F_READ_TAG_RECORD);
    rg_snap_add(&snap, "reader", r, sizeof *r);
    rg_snap_add(&snap, "key", key, sizeof *key);
    SAVE();
    int rr = rs_skeleton_read_tag_record(r, key);
    MID(F_READ_TAG_RECORD);
    int c = cpp_skeleton_read_tag_record(r, key);
    rg_ck_i(&k, "result", rr, c);
    END();
    return c;
}
int skeleton_read_tag_records(FileReader *r, anim_pos_key *keys, unsigned int n)
{
    // The keys must fit the snapshot (32 KB): about 800 keys.
    bool fits = (unsigned long long)n * sizeof(anim_pos_key) + sizeof *r <= RG_SNAP_BYTES;
    if (!memory_reader(r) || !fits)
        RG_TRACE_ONLY(&M, F_READ_TAG_RECORDS, cpp_skeleton_read_tag_records(r, keys, n));
    if (!compare_now(F_READ_TAG_RECORDS))
        return cpp_skeleton_read_tag_records(r, keys, n);
    BEGIN(F_READ_TAG_RECORDS);
    rg_snap_add(&snap, "reader", r, sizeof *r);
    rg_snap_add(&snap, "keys", keys, (size_t)n * sizeof(anim_pos_key));
    SAVE();
    int rr = rs_skeleton_read_tag_records(r, keys, n);
    MID(F_READ_TAG_RECORDS);
    int c = cpp_skeleton_read_tag_records(r, keys, n);
    rg_ck_i(&k, "result", rr, c);
    END();
    return c;
}

// ---- character.cpp

void ca_vertex_weights::add(ubyte bone, ubyte weight)
{
    if (!compare_now(F_VW_ADD)) {
        CPP_VW(this)->cpp_add(bone, weight);
        return;
    }
    BEGIN(F_VW_ADD);
    rg_snap_add(&snap, "weights", this, sizeof *this);
    SAVE();
    rs_skeleton_vw_add(this, bone, weight);
    MID(F_VW_ADD);
    CPP_VW(this)->cpp_add(bone, weight);
    END();
}
void ca_vertex_weights::clear_b(int a, int b)
{
    if (!compare_now(F_VW_CLEAR_B)) {
        CPP_VW(this)->cpp_clear_b(a, b);
        return;
    }
    BEGIN(F_VW_CLEAR_B);
    rg_snap_add(&snap, "weights", this, sizeof *this);
    SAVE();
    rs_skeleton_vw_clear_b(this, a, b);
    MID(F_VW_CLEAR_B);
    CPP_VW(this)->cpp_clear_b(a, b);
    END();
}
void ca_character::free_skeletons() { RG_TRACE_ONLY(&M, F_FREE_SKELETONS, CPP_CA(this)->cpp_free_skeletons()); }
void ca_character::free_skeleton(int index) { RG_TRACE_ONLY(&M, F_FREE_SKELETON, CPP_CA(this)->cpp_free_skeleton(index)); }
void ca_character::lock_skeleton_count()
{
    if (!compare_now(F_LOCK)) {
        CPP_CA(this)->cpp_lock_skeleton_count();
        return;
    }
    BEGIN(F_LOCK);
    rg_snap_add(&snap, "character", this, sizeof *this);
    SAVE();
    rs_skeleton_lock_skeleton_count(this);
    MID(F_LOCK);
    CPP_CA(this)->cpp_lock_skeleton_count();
    END();
}
void ca_character::unlock_skeleton_count() { RG_TRACE_ONLY(&M, F_UNLOCK, CPP_CA(this)->cpp_unlock_skeleton_count()); }
// The trigger functions write the skeleton's trigger slots (and add the name to the string pool, see the head).
#define TRIGGER_FN(F, rs_call, cpp_call)                                                                               \
    do {                                                                                                               \
        if (!compare_now(F)) {                                                                                         \
            cpp_call;                                                                                                  \
            return;                                                                                                    \
        }                                                                                                              \
        BEGIN(F);                                                                                                      \
        rg_snap_add(&snap, "skeleton", skeletons[anim], sizeof(skeleton));                                            \
        SAVE();                                                                                                        \
        rs_call;                                                                                                       \
        MID(F);                                                                                                        \
        cpp_call;                                                                                                      \
        END();                                                                                                         \
    } while (0)
void ca_character::add_skeleton_trigger(int anim, const char *name, float frame)
{
    TRIGGER_FN(F_ADD_TRIGGER, rs_skeleton_add_skeleton_trigger(this, anim, name, frame),
               CPP_CA(this)->cpp_add_skeleton_trigger(anim, name, frame));
}
void ca_character::ensure_skeleton_trigger(int anim, const char *name, float frame)
{
    TRIGGER_FN(F_ENSURE_TRIGGER, rs_skeleton_ensure_skeleton_trigger(this, anim, name, frame),
               CPP_CA(this)->cpp_ensure_skeleton_trigger(anim, name, frame));
}
void ca_character::set_skeleton_trigger_time(int anim, const char *name, float frame)
{
    TRIGGER_FN(F_SET_TRIGGER_TIME, rs_skeleton_set_skeleton_trigger_time(this, anim, name, frame),
               CPP_CA(this)->cpp_set_skeleton_trigger_time(anim, name, frame));
}
bool ca_character::load_shadow(const char *name, ca_mesh *m)
{
    RG_TRACE_ONLY(&M, F_LOAD_SHADOW, CPP_CA(this)->cpp_load_shadow(name, m));
}
#define FIND_FN(F, rs_call, cpp_call)                                                                                  \
    do {                                                                                                               \
        if (!compare_now(F))                                                                                           \
            return cpp_call;                                                                                           \
        BEGIN(F);                                                                                                      \
        SAVE();                                                                                                        \
        int r = rs_call;                                                                                               \
        MID(F);                                                                                                        \
        int c = cpp_call;                                                                                              \
        rg_ck_i(&k, "result", r, c);                                                                                   \
        END();                                                                                                         \
        return c;                                                                                                      \
    } while (0)
int ca_character::find_state_skeleton(const char *name)
{
    FIND_FN(F_FIND_STATE, rs_skeleton_find_state_skeleton(this, name), CPP_CA(this)->cpp_find_state_skeleton(name));
}
int ca_character::find_action_skeleton(const char *name)
{
    FIND_FN(F_FIND_ACTION, rs_skeleton_find_action_skeleton(this, name), CPP_CA(this)->cpp_find_action_skeleton(name));
}
int ca_character::find_mesh_tag(const char *name)
{
    FIND_FN(F_FIND_MESH_TAG, rs_skeleton_find_mesh_tag(this, name), CPP_CA(this)->cpp_find_mesh_tag(name));
}
int ca_character::report_memory() { RG_TRACE_ONLY(&M, F_REPORT_MEMORY, CPP_CA(this)->cpp_report_memory()); }
void ca_character::reload_mesh(int lod) { RG_TRACE_ONLY(&M, F_RELOAD_MESH, CPP_CA(this)->cpp_reload_mesh(lod)); }
void ca_character::replace_texture(int index, const char *file)
{
    RG_TRACE_ONLY(&M, F_REPLACE_TEXTURE, CPP_CA(this)->cpp_replace_texture(index, file));
}
int ca_character::get_lod_index()
{
    FIND_FN(F_GET_LOD_INDEX, rs_skeleton_get_lod_index(this), CPP_CA(this)->cpp_get_lod_index());
}
void ca_init(int pool_size) { RG_TRACE_ONLY(&M, F_CA_INIT, cpp_ca_init(pool_size)); }
void character_clear(ca_character *c)
{
    if (!compare_now(F_CHARACTER_CLEAR)) {
        cpp_character_clear(c);
        return;
    }
    BEGIN(F_CHARACTER_CLEAR);
    rg_snap_add(&snap, "character", c, sizeof *c);
    SAVE();
    rs_skeleton_character_clear(c);
    MID(F_CHARACTER_CLEAR);
    cpp_character_clear(c);
    END();
}
void ca_close() { RG_TRACE_ONLY(&M, F_CA_CLOSE, cpp_ca_close()); }
void character_unload(ca_character *c) { RG_TRACE_ONLY(&M, F_CHARACTER_UNLOAD, cpp_character_unload(c)); }
ca_character *ca_find_character(const char *name)
{
    if (!compare_now(F_FIND_CHARACTER))
        return cpp_ca_find_character(name);
    BEGIN(F_FIND_CHARACTER);
    SAVE();
    ca_character *r = rs_skeleton_ca_find_character(name);
    MID(F_FIND_CHARACTER);
    ca_character *c = cpp_ca_find_character(name);
    rg_ck_p(&k, "result", r, c);
    END();
    return c;
}
ca_character *character_load(const char *const *names, int num_names, bool keep_loaded, int unused,
                             Mempool *model_pool, Mempool *char_pool)
{
    RG_TRACE_ONLY(&M, F_CHARACTER_LOAD, cpp_character_load(names, num_names, keep_loaded, unused, model_pool, char_pool));
}
ca_character *character_create_base(const char *const *names, int num_names, Mempool *model_pool, Mempool *char_pool)
{
    RG_TRACE_ONLY(&M, F_CREATE_BASE, cpp_character_create_base(names, num_names, model_pool, char_pool));
}
ca_mesh *ca_preload_alloc_slot()
{
    if (!compare_now(F_ALLOC_SLOT))
        return cpp_ca_preload_alloc_slot();
    BEGIN(F_ALLOC_SLOT);
    rg_snap_add(&snap, "ca_preload_slots", ca_preload_slots, sizeof ca_preload_slots);
    SAVE();
    ca_mesh *r = rs_skeleton_ca_preload_alloc_slot();
    MID(F_ALLOC_SLOT);
    ca_mesh *c = cpp_ca_preload_alloc_slot();
    rg_ck_p(&k, "result", r, c);
    END();
    return c;
}
void character_release(ca_character *c) { RG_TRACE_ONLY(&M, F_CHARACTER_RELEASE, cpp_character_release(c)); }
void character_release_all() { RG_TRACE_ONLY(&M, F_RELEASE_ALL, cpp_character_release_all()); }
int ca_preload_find(const char *name, int *offset, int *size)
{
    if (!compare_now(F_PRELOAD_FIND))
        return cpp_ca_preload_find(name, offset, size);
    BEGIN(F_PRELOAD_FIND);
    rg_snap_add(&snap, "offset", offset, sizeof *offset);
    rg_snap_add(&snap, "size", size, sizeof *size);
    SAVE();
    int r = rs_skeleton_ca_preload_find(name, offset, size);
    MID(F_PRELOAD_FIND);
    int c = cpp_ca_preload_find(name, offset, size);
    rg_ck_i(&k, "result", r, c);
    END();
    return c;
}

#endif // RUST_SKELETON_CHECK
#endif // RUST_SKELETON
