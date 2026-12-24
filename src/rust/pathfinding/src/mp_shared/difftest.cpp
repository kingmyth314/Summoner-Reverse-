// The differential test of the Rust port's mp_shared module (2026-12-23, round 15; src/rust/notes/mp_shared.md): the ported
// functions on random states, the C++ reference body (cpp_<name>, the units compiled with RUST_MP_SHARED) against the Rust export,
// with stand-ins for every game function they call. Each stand-in logs its call (an id and its arguments, strings by content) and
// answers from a hash of the case seed and the call's position in the log, so two sides that make the same calls in the same order
// get the same answers. After each side the log, the result, whether it left by the console's error jump and the world are kept;
// the world is written back before the other side runs. Also: mp_stub's data (stub_<name>) against the C++ units' tables and start
// values. Built and run by tools/rust-mp_shared-difftest.mjs. Not original code; no game files.
//
//   mp_shared-difftest.exe CASES SEED
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <setjmp.h>
#include <new>
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/console.h"
#include "vsdk/parse/parse.h"
#include "vsdk/vfile/file.h"
#include "vsdk/ca/character.h"
#include "vsdk/ca/character_instance.h"
#include "engine/ai/ai.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/objects/living_entity.h"
#include "summoner/summoner.h"
#include "summoner/gameplay.h"
#include "summoner/interface/interface.h"
#include "summoner/multi/multi.h"
#include "engine/rust/mp_shared_rust.h"

// ---- The units' data --------------------------------------------------------------------------------------------------------
#define SCREEN(v, n) extern ui_button_def v##_button_defs[n]; extern ui_button_state v##_buttons[n];
SCREEN(mp_charselect, 34) SCREEN(gamecreate, 23) SCREEN(gamelist, 18) SCREEN(mp_levelselect, 15) SCREEN(pxochat, 34) SCREEN(itemtrade, 28)
extern int mp_charselect_scrollbar_bm, mp_charselect_scrollbar_bm_w, mp_charselect_scrollbar_bm_h, gamelist_scrollbar_bm, gamelist_scrollbar_bm_w,
    gamelist_scrollbar_bm_h, mp_levelselect_scrollbar_bm, mp_levelselect_thumb_w, mp_levelselect_thumb_h, pxochat_scrollbar_bm, pxochat_thumb_bm_w,
    pxochat_thumb_bm_h, itemtrade_scrollbar_bm, itemtrade_scrollbar_bm_w, itemtrade_scrollbar_bm_h, chat_num_lines, chat_input_mode, multi_path_type;
extern const char *mp_charselect_scrollbar_names[2], *gamelist_scrollbar_names[2], *mp_levelselect_scrollbar_names[2], *pxochat_scrollbar_names[2],
    *itemtrade_scrollbar_names[2];
extern char pxochat_motd[1024];
extern bool All_multi_levels;
extern Character living_list;        // a data stub of the tool
#define STUB_SCREEN(v, n) extern "C" ui_button_def stub_##v##_button_defs[n]; extern "C" ui_button_state stub_##v##_buttons[n];
STUB_SCREEN(mp_charselect, 34) STUB_SCREEN(gamecreate, 23) STUB_SCREEN(gamelist, 18) STUB_SCREEN(mp_levelselect, 15) STUB_SCREEN(pxochat, 34)
STUB_SCREEN(itemtrade, 28)
extern "C" const char *stub_mp_charselect_scrollbar_names[2], *stub_gamelist_scrollbar_names[2], *stub_mp_levelselect_scrollbar_names[2],
    *stub_pxochat_scrollbar_names[2], *stub_itemtrade_scrollbar_names[2];
extern "C" int stub_multi_path_type;
extern "C" bool stub_All_multi_levels;
extern "C" unsigned char stub_mp_player_list[0xc8];

// ---- The call log and the answers ---------------------------------------------------------------------------------------------
static uint64_t case_seed;
static int call_no;
static uint64_t mix(uint64_t x)
{
    x ^= x >> 33; x *= 0xff51afd7ed558ccdull; x ^= x >> 33; x *= 0xc4ceb9fe1a85ec53ull; x ^= x >> 33;
    return x;
}
static uint64_t ans(int id) { return mix(case_seed * 0x9e3779b97f4a7c15ull + (uint64_t)call_no * 1000003u + (uint64_t)id); }
static int ans_int(int id, int n) { return (int)(ans(id) % (uint64_t)n); }
#define LOG_MAX 4096
struct log_t { int n; uint64_t v[LOG_MAX]; };
static log_t *cur_log;
static void lg(uint64_t x) { if (cur_log->n < LOG_MAX) cur_log->v[cur_log->n++] = x; }
static uint64_t sh(const char *s)
{
    if (!s) return 0x5a5a;
    uint64_t h = 1469598103934665603ull;
    for (; *s; s++) h = (h ^ (unsigned char)*s) * 1099511628211ull;
    return h;
}
static uint64_t mh(const void *p, size_t n)
{
    uint64_t h = 1469598103934665603ull;
    for (size_t i = 0; i < n; i++) h = (h ^ ((const unsigned char *)p)[i]) * 1099511628211ull;
    return h;
}
static void call(int id) { lg(0x1000 + id); call_no++; }

// ---- The stand-ins ----------------------------------------------------------------------------------------------------------------
static jmp_buf err_jmp;
static float the_scale;
static int words_left;
static const char *const words[] = { "a", "Test", "my layout", "", "x1", "PXO" };
static const char *const names[] = { "Joseph", "joseph", "Flece", "Wolf", "WOLF", "masad", "lenele", "" };
#define N_NAMES 8
static Character *chars[6];
static character_instance *insts[6];

float ui_get_scale() { call(1); return the_scale; }
int bm_load(const char *name, int path, int unk) { call(2); lg(sh(name)); lg(path); lg(unk); return ans_int(1, 12) == 0 ? -1 : ans_int(2, 5000); }
void bm_get_dimensions(int bm, int *w, int *h)
{
    call(3); lg(bm);
    *w = ans_int(1, 1500); *h = ans_int(2, 1100);
}
bool progress_update(int f) { call(4); lg(f); return false; }
void pxo_login_reset() { call(5); }
void print_to_console(const char *t, int f) { call(6); lg(sh(t)); lg(f); }
void game_pause(int a, int b) { call(7); lg(a); lg(b); }
void file_change_ext(char *out, const char *name, const char *ext) { call(8); lg(sh(name)); lg(sh(ext)); if (out != name) strcpy(out, name); strcat(out, ext); }
void process_command(int types)
{
    call(9); lg(types);
    if (ans_int(1, 24) == 0)
        longjmp(err_jmp, 1);
    arg_type = types;
    if (types & ARG_STRING) {
        if ((types & ARG_NONE) && words_left <= 0) { arg_type = ARG_NONE; return; }
        words_left--;
        arg_type = ARG_STRING;
        strcpy(next_arg, words[ans_int(2, 6)]);
    } else if (types & ARG_INT) {
        arg_type = ARG_INT;
        command_argument_int = ans_int(3, 7) - 2;
    } else {
        static const int t[] = { ARG_TRUE, ARG_FALSE, ARG_NONE, ARG_TRUE | ARG_NONE, 0 };
        arg_type = t[ans_int(4, 5)];
    }
}
int monster_layout_load(const char *f) { call(10); lg(sh(f)); return ans_int(1, 3) - 1; }
int monster_layout_save(const char *f) { call(11); lg(sh(f)); return ans_int(1, 3) - 1; }
// The frame objects: both sides' constructors and destructors log the same.
TextFile::TextFile() { call(12); }
TextFile::~TextFile() { call(13); }
int TextFile::Open(const char *n, int p) { call(14); lg(sh(n)); lg(p); return ans_int(1, 3) ? 0 : -1; }
void TextFile::Close() { call(15); }
bool TextFile::Accept(const char *s) { call(16); lg(sh(s)); return ans_int(1, 2); }
int TextFile::ParseString(char *d, int n, char a, char b) { call(17); lg(n); lg(a); lg(b); sprintf(d, "server%d.example", ans_int(1, 100)); return (int)strlen(d); }
File::File() { call(18); }
File::~File() { call(19); }
int File::open(const char *n, int m, int p) { call(20); lg(sh(n)); lg(m); lg(p); return ans_int(1, 5) ? 0 : -1 - ans_int(2, 5); }
int File::close() { call(21); return ans_int(1, 3) - 1; }
static int records_left;
int File::read_int(int v, int d)
{
    static const int t[] = { 4, 5, 7, 7, 9 };
    call(22); lg(v); lg(d);
    if (records_left <= 0) return 0;
    records_left--;
    return t[ans_int(1, 5)];
}
void File::read_string_buf(char *b, int n, int v, const char *d) { call(23); lg(n); lg(v); lg(sh(d)); strcpy(b, names[ans_int(1, N_NAMES)]); }
void File::read_vector(vector3 *o, int v, const vector3 *d) { call(24); lg(v); lg(d == &file_zero_vector); for (int i = 0; i < 3; i++) ((float *)o)[i] = (float)ans_int(i, 9999) * 0.37f; }
void File::read_matrix(matrix *o, int v, const matrix *d) { call(25); lg(v); lg(d == &file_default_matrix); for (int i = 0; i < 9; i++) ((float *)o)[i] = (float)ans_int(i, 999) * 0.013f; }
void File::set_version(int v) { call(26); lg(v); }
bool File::check_version(int v) { call(27); lg(v); return ans_int(1, 4) != 0; }
void File::write_int(int v) { call(28); lg(v); }
void File::write_string(const char *s, int n) { call(29); lg(sh(s)); lg(n); }
void File::write_vector(const vector3 *v) { call(30); lg(mh(v, 12)); }
void File::write_matrix(const matrix *m) { call(31); lg(mh(m, 36)); }
extern "C" {
void file_objects_File_ctor(void *) { call(18); }
void file_objects_File_dtor(void *) { call(19); }
void file_objects_TextFile_ctor(void *) { call(12); }
void file_objects_TextFile_dtor(void *) { call(13); }
int file_objects_TextFile_Open(void *p, const char *n, int path) { return ((TextFile *)p)->Open(n, path); }
void exp_log_c(const char *, ...) {}
}
static int char_no(const Character *c) { for (int i = 0; i < 6; i++) if (chars[i] == c) return i; return c == &living_list ? 99 : -1; }
// delete c: the destructor (not virtual) logs, operator delete frees nothing (the test keeps its six characters).
extern "C" void dt_char_dtor(Character *c) __asm__("_ZN9CharacterD1Ev");
extern "C" void dt_char_dtor(Character *c) { call(32); lg(char_no(c)); }
void operator delete(void *) noexcept {}
int charinfo_find_by_name(const char *n) { call(33); lg(sh(n)); return ans_int(1, 100) - 1; }
Character *living_entity_create(int t, int ci, const vector3 *p, const matrix *o, bool a, int b, int c, int d, bool e)
{
    call(34); lg(t); lg(ci); lg(mh(p, 12)); lg(mh(o, 36)); lg(a); lg(b); lg(c); lg(d); lg(e);
    return chars[ans_int(1, 6)];
}
void ai_state::reset() { call(35); for (int i = 0; i < 6; i++) if (&chars[i]->ai == this) lg(i); }
void mp_broadcast_packet_3e() { call(36); }
void mp_send_new_lep(Character *c) { call(37); lg(char_no(c)); }

// ---- The functions under test ---------------------------------------------------------------------------------------------------------
static int rs_result, layout_case;
static const char *const layout_names[] = { "a.mlo", "b c.mlo" };
struct fn_t { const char *name; void (*rs)(); void (*cpp)(); };
#define FN(n) { #n, rs_mp_shared_##n, cpp_##n }
static void rs_ls() { rs_result = rs_mp_shared_monster_layout_save(layout_names[layout_case]); }
static void cp_ls() { rs_result = cpp_monster_layout_save(layout_names[layout_case]); }
static void rs_ll() { rs_result = rs_mp_shared_monster_layout_load(layout_names[layout_case]); }
static void cp_ll() { rs_result = cpp_monster_layout_load(layout_names[layout_case]); }
static const fn_t fns[] = {
    FN(mp_charcreate_load_bitmaps), FN(gamecreate_load_bitmaps), FN(gamelist_load_bitmaps), FN(mp_levelselect_load_bitmaps),
    FN(pxochat_load_bitmaps), FN(itemtrade_load_bitmaps), FN(chat_reset), FN(pxo_read_config),
    { "monster_layout_save", rs_ls, cp_ls }, { "monster_layout_load", rs_ll, cp_ll },
    FN(cmd_load_mlayout), FN(cmd_save_mlayout), FN(cmd_all_multi_levels), FN(cmd_Multi_path_type),
};
static const int N_FNS = (int)(sizeof fns / sizeof fns[0]);

// ---- The world ---------------------------------------------------------------------------------------------------------------------------
static struct { void *p; size_t n; } world[96];
static int n_world;
static size_t world_bytes;
static void add(void *p, size_t n) { world[n_world].p = p; world[n_world++].n = n; world_bytes += n; }
#define ADD(v) add((void *)&(v), sizeof(v))
static void world_get(unsigned char *b) { for (int i = 0; i < n_world; b += world[i++].n) memcpy(b, world[i].p, world[i].n); }
static void world_set(const unsigned char *b) { for (int i = 0; i < n_world; b += world[i++].n) memcpy(world[i].p, b, world[i].n); }
static uint64_t rs;
static int rnd(int n) { rs = mix(rs + 0x9e3779b97f4a7c15ull); return (int)(rs % (uint64_t)n); }

static int check_data()
{
    int bad = 0;
#define TAB(v) if (memcmp(v##_button_defs, stub_##v##_button_defs, sizeof(v##_button_defs))) bad++, printf("  mp_stub data: " #v "_button_defs differs\n"); \
               if (memcmp(v##_buttons, stub_##v##_buttons, sizeof(v##_buttons))) bad++, printf("  mp_stub data: " #v "_buttons differs\n");
    TAB(mp_charselect) TAB(gamecreate) TAB(gamelist) TAB(mp_levelselect) TAB(pxochat) TAB(itemtrade)
#define SB(v) for (int i = 0; i < 2; i++) if (strcmp(v##_scrollbar_names[i], stub_##v##_scrollbar_names[i])) bad++, printf("  mp_stub data: " #v "_scrollbar_names differs\n");
    SB(mp_charselect) SB(gamelist) SB(mp_levelselect) SB(pxochat) SB(itemtrade)
    if (multi_path_type != stub_multi_path_type || All_multi_levels != stub_All_multi_levels)
        bad++, printf("  mp_stub data: a command's variable differs\n");
    alignas(16) unsigned char raw[sizeof(mp_player)] = { 0 };
    mp_player *p = new (raw) mp_player;      // the implicit constructor: the three timers
    if (memcmp(p, stub_mp_player_list, sizeof(mp_player)))
        bad++, printf("  mp_stub data: mp_player_list differs\n");
    printf("mp_stub data: 6 tables, 5 name pairs, 2 variables, the player list's head: %d differences\n", bad);
    return bad;
}
GameTimer::GameTimer() { value = -1; }
RealtimeTimer::RealtimeTimer() { value = -1; }

int main(int argc, char **argv)
{
    setvbuf(stdout, NULL, _IONBF, 0);
    int cases = argc > 1 ? atoi(argv[1]) : 20000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], 0, 10) : 1;
    int bad = check_data();
    for (int i = 0; i < 6; i++) {
        chars[i] = (Character *)calloc(1, sizeof(Character) + 16);
        insts[i] = (character_instance *)calloc(1, sizeof(character_instance));
        chars[i]->instance = insts[i];
        insts[i]->character = (ca_character *)calloc(1, sizeof(ca_character));
        add(&chars[i]->pos, sizeof(vector3));
        add(&chars[i]->orient, sizeof(matrix));
        ADD(chars[i]->type);
        ADD(chars[i]->live_next);
        add(insts[i]->character->name, sizeof(insts[i]->character->name));
    }
    ADD(living_list.live_next);
    ADD(mp_charselect_buttons); ADD(gamecreate_buttons); ADD(gamelist_buttons); ADD(mp_levelselect_buttons); ADD(pxochat_buttons); ADD(itemtrade_buttons);
    ADD(mp_charselect_scrollbar_bm); ADD(mp_charselect_scrollbar_bm_w); ADD(mp_charselect_scrollbar_bm_h); ADD(gamelist_scrollbar_bm);
    ADD(gamelist_scrollbar_bm_w); ADD(gamelist_scrollbar_bm_h); ADD(mp_levelselect_scrollbar_bm); ADD(mp_levelselect_thumb_w); ADD(mp_levelselect_thumb_h);
    ADD(pxochat_scrollbar_bm); ADD(pxochat_thumb_bm_w); ADD(pxochat_thumb_bm_h); ADD(itemtrade_scrollbar_bm); ADD(itemtrade_scrollbar_bm_w);
    ADD(itemtrade_scrollbar_bm_h); ADD(chat_num_lines); ADD(chat_input_mode); ADD(pxochat_motd); ADD(pxo_cfg); ADD(All_multi_levels); ADD(multi_path_type);
    add(string_buffer, 0x200); add(next_arg, 256); ADD(arg_type); ADD(command_argument_int); ADD(calling_a_command_function);
    ADD(doing_help_for_comand); ADD(checking_status_for_command); ADD(resolution_index); ADD(ui_hires); ADD(path_interface); ADD(path_internal_copy);
    ADD(game_flags);
    ui_bitmap_suffix_tga[0] = "640.tga";
    ui_bitmap_suffix_tga[1] = "1024.tga";
    static mp_player me;
    unsigned char *w0 = (unsigned char *)malloc(world_bytes), *w1 = (unsigned char *)malloc(world_bytes), *w2 = (unsigned char *)malloc(world_bytes);
    static log_t l1, l2;
    int total = 0, per = cases / N_FNS;
    for (int f = 0; f < N_FNS; f++) {
        int diffs = 0, jumps = 0, distinct = 0;
        for (int c = 0; c < per; c++) {
            case_seed = mix(seed * 7919 + f * 1000003ull + c);
            rs = case_seed;
            for (int i = 0; i < n_world; i++)
                for (size_t k = 0; k < world[i].n; k++)
                    if (world[i].n >= 0x18) ((unsigned char *)world[i].p)[k] = (unsigned char)rnd(256);
            // valid values where the functions follow them
            Character *prev = &living_list;
            int nc = rnd(7);
            for (int i = 0; i < 6; i++) {
                static const int types[] = { 0, 4, 5, 6, 7, 7, 8, 9 };
                chars[i]->type = types[rnd(8)];
                strcpy(insts[i]->character->name, names[rnd(N_NAMES)]);
                chars[i]->live_next = NULL;
                if (i < nc) prev->live_next = chars[i], prev = chars[i];
            }
            prev->live_next = &living_list;
            strcpy(level_filename, names[rnd(2) ? 5 : rnd(N_NAMES)]);
            resolution_index = rnd(3); ui_hires = rnd(2); path_interface = rnd(100); path_internal_copy = rnd(100);
            static const float scales[] = { 1.0f, 1.3333334f, 0.7f, 1.6f, 2.0833333f, 0.625f, 3.1f };
            the_scale = scales[rnd(7)];
            game_flags = rnd(4) ? 1 : 2; mp_local_player = rnd(3) ? &me : NULL; me.flags = rnd(2);
            calling_a_command_function = rnd(4) != 0; doing_help_for_comand = rnd(3) == 0; checking_status_for_command = rnd(3) == 0;
            All_multi_levels = rnd(2); multi_path_type = rnd(4); chat_num_lines = rnd(9); chat_input_mode = rnd(4); arg_type = 0;
            layout_case = rnd(2);
            int wl = 1 + rnd(3), rl = rnd(6);
            world_get(w0);
            int j[2], res[2];
            for (int side = 0; side < 2; side++) {
                world_set(w0);
                cur_log = side ? &l2 : &l1; cur_log->n = 0; call_no = 0; words_left = wl; records_left = rl; rs_result = 0;
                volatile int jumped = 0;
                if (setjmp(err_jmp) == 0) (side ? fns[f].cpp : fns[f].rs)(); else jumped = 1;
                j[side] = jumped; res[side] = rs_result;
                world_get(side ? w2 : w1);
            }
            jumps += j[1]; distinct += l2.n > 1;
            if (j[0] != j[1] || res[0] != res[1] || l1.n != l2.n || memcmp(l1.v, l2.v, l1.n * 8) || memcmp(w1, w2, world_bytes)) {
                if (diffs++ == 0) printf("  %s: case %d: jump %d/%d result %d/%d calls %d/%d world %s\n", fns[f].name, c, j[0], j[1], res[0], res[1], l1.n, l2.n, memcmp(w1, w2, world_bytes) ? "differs" : "equal");
            }
        }
        printf("  %-30s %7d calls %7d differences (%d with calls out, %d error jumps)\n", fns[f].name, per, diffs, distinct, jumps);
        total += diffs;
    }
    printf("mp_shared difftest total: %d cases, %d differences\n", per * N_FNS, total);
    fflush(stdout);
    return total || bad ? 1 : 0;
}
