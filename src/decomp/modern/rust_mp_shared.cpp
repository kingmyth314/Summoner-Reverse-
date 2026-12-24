// The Rust port, round 15 (docs/future/rust-port.md, 2026-12-23): the glue of the module mp_shared (what the multiplayer
// units do in a single-player game: the screens' start-up bitmaps, chat_reset, the PXO settings, four console commands) for
// tools/link-build.mjs --rust / --rust-check. Empty without RUST_MP_SHARED. Not original code. Notes: src/rust/notes/mp_shared.md.
//
// --rust: each public name forwards to the Rust export rs_mp_shared_<name>.
// Check build (--rust-check), the outermost call only (the depth guard):
// - the six bitmap loaders: the C++ first, for real; then the Rust on the state before the call, with bm_load answered from
//   the C++'s result (the handles in the order of the records, the scroll bar's tile last; the asked name is compared with the
//   bitmap's own) and progress_update left out; the records, the tile's handle and size, and for the PXO chat its message of the
//   day and the login state are compared, the C++'s state stays.
// - chat_reset: compared (Rust first).
// - trace-only (files, other commands' parse state, characters): pxo_read_config, the monster layouts, the four commands. The
//   difftest (tools/rust-mp_shared-difftest.mjs) compares them.
// Differences go to experimental.log ("rust mp_shared: <name> differs ..."), with counters every 5 s and at exit.
//
// --retire mp_stub (RUST_MP_STUB_RETIRED): the multiplayer units are not in the exe; the forwarders and shims here stay, and one
// start-up slot registers the units' five console commands (rs_startup_mp_stub; the console keeps its commands sorted by name,
// so the slot's place in the start-up order does not matter).
#if defined(RUST_MP_SHARED) && !defined(RUST_MP_STUB_RETIRED)   // round 15 stage 2: nothing of this file is left in the retired build

#include <string.h>
#include "vsdk/bmpman/bmpman.h"
#include "vsdk/os/console.h"
#include "vsdk/os/registry.h"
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
#include "summoner/unnamed_mlayout_0x43f9d0.h"
#include "summoner/unnamed_worldmap_automap_0x42f1e0.h"
#include "summoner/multi/multi.h"
#include "engine/rust/mp_shared_rust.h"
#include "engine/rust/rust_glue.h"
#include "experimental/experimental.h"
#include "modern/modern.h"

// The public names the units' callers use (some have no header).
void mp_charcreate_load_bitmaps();
void gamecreate_load_bitmaps();
void gamelist_load_bitmaps();
void mp_levelselect_load_bitmaps();
void pxochat_load_bitmaps();
void itemtrade_load_bitmaps();
void chat_reset();
void pxo_read_config();
int monster_layout_save(const char *filename);
int monster_layout_load(const char *filename);
void cmd_load_mlayout();
void cmd_save_mlayout();
void cmd_all_multi_levels();
void cmd_Multi_path_type();

static const char *const fn_names[RS_MP_SHARED_COUNT] = {
    "mp_charcreate_load_bitmaps", "gamecreate_load_bitmaps", "gamelist_load_bitmaps", "mp_levelselect_load_bitmaps",
    "pxochat_load_bitmaps", "itemtrade_load_bitmaps", "chat_reset", "pxo_read_config", "monster_layout_save",
    "monster_layout_load", "cmd_load_mlayout", "cmd_save_mlayout", "cmd_all_multi_levels", "cmd_Multi_path_type",
};
static const unsigned char fn_checked[RS_MP_SHARED_COUNT] = { 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0 };
RG_COUNTERS(RS_MP_SHARED_COUNT);
RG_MODULE(M, "mp_shared", RS_MP_SHARED_COUNT, fn_names, rs_mp_shared_counters, fn_checked);
static const rg_report_fmt fmt = { 6, false, true, NULL, NULL, NULL, NULL, RG_NC_PER_SIDE, true, NULL, NULL, false };
#ifdef RUST_MP_SHARED_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif

// The planted fault is read at the first call, not at the first frame: the loaders run before the first frame.
static void fault_init()
{
    static bool done;
    if (done)
        return;
    done = true;
    rs_mp_shared_fault = exp_ini_int("Debug", "RustMpSharedFault", 0);
    if (rs_mp_shared_fault)
        exp_log("rust mp_shared: PLANTED FAULT %d ([Debug] RustMpSharedFault): a test run, not a game", rs_mp_shared_fault);
}
static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }
void rust_mp_shared_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust mp_shared: %s", check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
void rust_mp_shared_level_loaded() {}

// ---- The check build's replay of the bitmap loads ----------------------------------------------------------------------
#ifdef RUST_MP_SHARED_CHECK
static struct {
    bool on;
    int handles[64], n, pos;
    rg_check *k;
} replay;
static int replay_load(const char *name)
{
    if (replay.pos >= replay.n) {
        rg_note(replay.k, " load %d (%s): the C++ made %d;", replay.pos + 1, name, replay.n);
        return -1;
    }
    int bm = replay.handles[replay.pos++];
    const char *have = bm >= 0 ? bm_get_filename(bm) : NULL;
    size_t len = strcspn(name, ".");
    if (have && (_strnicmp(have, name, len) || (have[len] && have[len] != '.')))
        rg_note(replay.k, " load %d asks %s, the C++ loaded %s;", replay.pos, name, have);
    return bm;
}
#endif

// ---- The shims (the Rust's calls out of the module) --------------------------------------------------------------------
extern "C" {
float mp_shared_cb_ui_get_scale() { return ui_get_scale(); }
int mp_shared_cb_bm_load(const char *name, int path_id, int unk)
{
#ifdef RUST_MP_SHARED_CHECK
    if (replay.on)
        return replay_load(name);
#endif
    return bm_load(name, path_id, unk);
}
void mp_shared_cb_bm_get_dimensions(int bm, int *w, int *h) { bm_get_dimensions(bm, w, h); }
void mp_shared_cb_progress_update(int a)
{
#ifdef RUST_MP_SHARED_CHECK
    if (replay.on)
        return;
#endif
    progress_update(a);
}
void mp_shared_cb_pxo_login_reset() { pxo_login_reset(); }
// The console.
void mp_shared_cb_process_command(int arg_types) { process_command(arg_types); }
void mp_shared_cb_print_to_console(const char *text, int flags) { print_to_console(text, flags); }
void mp_shared_cb_game_pause(int a, int b) { game_pause(a, b); }
void mp_shared_cb_file_change_ext(char *out, const char *name, const char *ext) { file_change_ext(out, name, ext); }
int mp_shared_cb_monster_layout_load(const char *filename) { return monster_layout_load(filename); }
int mp_shared_cb_monster_layout_save(const char *filename) { return monster_layout_save(filename); }
// TextFile and File (the objects are the Rust's, built by the file_objects_* constructors).
bool mp_shared_cb_tf_accept(void *tf, const char *s) { return ((TextFile *)tf)->Accept(s); }
int mp_shared_cb_tf_parse_string(void *tf, char *buf, int size, char open, char close) { return ((TextFile *)tf)->ParseString(buf, size, open, close); }
void mp_shared_cb_tf_close(void *tf) { ((TextFile *)tf)->Close(); }
int mp_shared_cb_f_open(void *f, const char *name, int mode, int path_id) { return ((File *)f)->open(name, mode, path_id); }
int mp_shared_cb_f_close(void *f) { return ((File *)f)->close(); }
int mp_shared_cb_f_read_int(void *f) { return ((File *)f)->read_int(0, 0); }
void mp_shared_cb_f_read_string_buf(void *f, char *buf, int max) { ((File *)f)->read_string_buf(buf, max, 0, NULL); }
void mp_shared_cb_f_read_vector(void *f, void *v) { ((File *)f)->read_vector((vector3 *)v, 0, &file_zero_vector); }
void mp_shared_cb_f_read_matrix(void *f, void *m) { ((File *)f)->read_matrix((matrix *)m, 0, &file_default_matrix); }
void mp_shared_cb_f_set_version(void *f, int v) { ((File *)f)->set_version(v); }
bool mp_shared_cb_f_check_version(void *f, int v) { return ((File *)f)->check_version(v); }
void mp_shared_cb_f_write_int(void *f, int v) { ((File *)f)->write_int(v); }
void mp_shared_cb_f_write_string(void *f, const char *s) { ((File *)f)->write_string(s, -1); }
void mp_shared_cb_f_write_vector(void *f, const void *v) { ((File *)f)->write_vector((const vector3 *)v); }
void mp_shared_cb_f_write_matrix(void *f, const void *m) { ((File *)f)->write_matrix((const matrix *)m); }
// The characters.
void *mp_shared_cb_living_head() { return &living_list; }
void *mp_shared_cb_living_next(void *c) { return ((Character *)c)->live_next; }
int mp_shared_cb_char_type(void *c) { return ((Character *)c)->type; }
const char *mp_shared_cb_char_file_name(void *c) { return ((Character *)c)->instance->character->name; }
void *mp_shared_cb_char_pos(void *c) { return &((Character *)c)->pos; }
void *mp_shared_cb_char_orient(void *c) { return &((Character *)c)->orient; }
void mp_shared_cb_char_ai_reset(void *c) { ((Character *)c)->ai.reset(); }
void mp_shared_cb_char_delete(void *c) { delete (Character *)c; }
int mp_shared_cb_charinfo_find_by_name(const char *name) { return charinfo_find_by_name(name); }
void *mp_shared_cb_living_entity_create(int type, int info, const void *pos, const void *orient)
{
    return living_entity_create(type, info, (const vector3 *)pos, (const matrix *)orient, true, 0, 0, 0, false);
}
const char *mp_shared_cb_level_filename() { return level_filename; }
// A network game only (the callers test it, as the C++).
bool mp_shared_cb_is_host() { return MP_IS_HOST(); }
void mp_shared_cb_mp_broadcast_packet_3e() { mp_broadcast_packet_3e(); }
void mp_shared_cb_mp_send_new_lep(void *c)
{
#ifndef RUST_MP_STUB_RETIRED
    mp_send_new_lep((Character *)c);
#else
    (void)c;
#endif
}
// mp_stub's (only used with --retire mp_stub).
int mp_stub_cb_registry_read(const char *name, char *out) { return os_registry_read_string_nodefault(NULL, name, out); }
void mp_stub_cb_gameseq_set_state(int state) { gameseq_set_state(state); }
// The placeholders' one line each (mp_stub, gr_stub): summonerfix.log, which is always written.
void mp_shared_cb_log(const char *text) { modern_log("%s", text); }
}

// The layouts the Rust data of mp_stub assumes (src/rust/pathfinding/src/mp_stub/data.rs asserts the same).
static_assert(sizeof(ui_button_def) == 0x40 && sizeof(ui_button_state) == 0x18, "mp_shared: the button records");
static_assert(sizeof(pxo_config) == 0x610 && offsetof(pxo_config, utracker_server) == 0x10, "mp_shared: pxo_config");
static_assert(sizeof(mp_player) == 0xc8 && offsetof(mp_player, socket) == 0x20 && offsetof(mp_player, join_timer) == 0x2c &&
                  offsetof(mp_player, object) == 0x30 && offsetof(mp_player, move_update_timer) == 0x70 && offsetof(mp_player, swi_timer) == 0x74,
              "mp_stub: mp_player");
static_assert(sizeof(mp_netgame) == 0x6c && sizeof(mp_packet_info) == 0x28 && MP_NUM_PACKET_TYPES == 66 && sizeof(mp_net_handle_map) == 4000,
              "mp_stub: the session data");
static_assert(sizeof(vector3) == 12 && sizeof(matrix) == 36, "mp_shared: vector3, matrix");

#ifndef MP_SHARED_DIFFTEST   // the difftest defines the public names itself
#ifndef RUST_MP_SHARED_CHECK
// ---- --rust: the public names forward to the Rust ----------------------------------------------------------------------
#define FWD(name) void name() { fault_init(); rs_mp_shared_##name(); }
FWD(mp_charcreate_load_bitmaps)
FWD(gamecreate_load_bitmaps)
FWD(gamelist_load_bitmaps)
FWD(mp_levelselect_load_bitmaps)
FWD(pxochat_load_bitmaps)
FWD(itemtrade_load_bitmaps)
FWD(chat_reset)
FWD(pxo_read_config)
FWD(cmd_load_mlayout)
FWD(cmd_save_mlayout)
FWD(cmd_all_multi_levels)
FWD(cmd_Multi_path_type)
int monster_layout_save(const char *filename) { return rs_mp_shared_monster_layout_save(filename); }
int monster_layout_load(const char *filename) { return rs_mp_shared_monster_layout_load(filename); }
#else
// ---- --rust-check ------------------------------------------------------------------------------------------------------
extern ui_button_state mp_charselect_buttons[34], gamecreate_buttons[23], gamelist_buttons[18], mp_levelselect_buttons[15],
    pxochat_buttons[34], itemtrade_buttons[28];
extern int mp_charselect_scrollbar_bm, mp_charselect_scrollbar_bm_w, mp_charselect_scrollbar_bm_h;
extern int gamelist_scrollbar_bm, gamelist_scrollbar_bm_w, gamelist_scrollbar_bm_h;
extern int mp_levelselect_scrollbar_bm, mp_levelselect_thumb_w, mp_levelselect_thumb_h;
extern int pxochat_scrollbar_bm, pxochat_thumb_bm_w, pxochat_thumb_bm_h;
extern int itemtrade_scrollbar_bm, itemtrade_scrollbar_bm_w, itemtrade_scrollbar_bm_h;
extern int chat_num_lines, chat_input_mode;
extern char pxochat_motd[1024];

static rg_snapshot snap;

static void compare_loader(int f, void (*rs)(), void (*cpp)(), ui_button_state *b, int n, int *bm, int *w, int *h, bool pxo)
{
    rg_check k;
    fault_init();
    rg_begin(&k, &M, f);
    rg_snap_clear(&snap);
    rg_snap_add(&snap, "buttons", b, n * sizeof(*b));
    if (bm) {
        rg_snap_add(&snap, "scrollbar_bm", bm, sizeof(int));
        rg_snap_add(&snap, "scrollbar_w", w, sizeof(int));
        rg_snap_add(&snap, "scrollbar_h", h, sizeof(int));
    }
    if (pxo) {
        RG_SNAP_VAR(&snap, pxochat_motd);
        RG_SNAP_VAR(&snap, pxo_login_state);
    }
    rg_snap_save(&snap);
    M.cpp[f]++;
    cpp();
    replay.n = replay.pos = 0;
    for (int i = 0; i < n; i++)
        if (b[i].bitmap != -1)
            replay.handles[replay.n++] = b[i].bitmap;
    if (bm)
        replay.handles[replay.n++] = *bm;
    rg_snap_mid(&snap);
    replay.k = &k;
    replay.on = true;
    rs();
    replay.on = false;
    rg_ck_i(&k, "loads", replay.pos, replay.n);
    rg_snap_compare(&snap, &k, false);
    rg_snap_copy_in(&snap, snap.first);   // the game keeps the C++'s state
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}
#define LOADER(name, F, b, bm, w, h, pxo)                                                                                \
    void name()                                                                                                          \
    {                                                                                                                    \
        RG_NESTED(&M, F, cpp_##name());                                                                                  \
        compare_loader(F, rs_mp_shared_##name, cpp_##name, b, (int)(sizeof(b) / sizeof(b[0])), bm, w, h, pxo);            \
    }
LOADER(mp_charcreate_load_bitmaps, MS_CHARSELECT_BITMAPS, mp_charselect_buttons, &mp_charselect_scrollbar_bm,
       &mp_charselect_scrollbar_bm_w, &mp_charselect_scrollbar_bm_h, false)
LOADER(gamecreate_load_bitmaps, MS_GAMECREATE_BITMAPS, gamecreate_buttons, NULL, NULL, NULL, false)
LOADER(gamelist_load_bitmaps, MS_GAMELIST_BITMAPS, gamelist_buttons, &gamelist_scrollbar_bm, &gamelist_scrollbar_bm_w,
       &gamelist_scrollbar_bm_h, false)
LOADER(mp_levelselect_load_bitmaps, MS_LEVELSELECT_BITMAPS, mp_levelselect_buttons, &mp_levelselect_scrollbar_bm,
       &mp_levelselect_thumb_w, &mp_levelselect_thumb_h, false)
LOADER(pxochat_load_bitmaps, MS_PXOCHAT_BITMAPS, pxochat_buttons, &pxochat_scrollbar_bm, &pxochat_thumb_bm_w, &pxochat_thumb_bm_h, true)
LOADER(itemtrade_load_bitmaps, MS_ITEMTRADE_BITMAPS, itemtrade_buttons, &itemtrade_scrollbar_bm, &itemtrade_scrollbar_bm_w,
       &itemtrade_scrollbar_bm_h, false)

void chat_reset()
{
    RG_NESTED(&M, MS_CHAT_RESET, cpp_chat_reset());
    rg_check k;
    rg_begin(&k, &M, MS_CHAT_RESET);
    rg_snap_clear(&snap);
    RG_SNAP_VAR(&snap, chat_num_lines);
    RG_SNAP_VAR(&snap, chat_input_mode);
    rg_snap_save(&snap);
    rs_mp_shared_chat_reset();
    rg_snap_mid(&snap);
    M.cpp[MS_CHAT_RESET]++;
    cpp_chat_reset();
    rg_snap_compare(&snap, &k, true);
    if (rg_end(&k))
        rg_log_diff(&k, "compared calls):%s", k.why);
}
void pxo_read_config() { RG_TRACE_ONLY(&M, MS_PXO_READ_CONFIG, cpp_pxo_read_config()); }
int monster_layout_save(const char *filename) { RG_TRACE_ONLY(&M, MS_LAYOUT_SAVE, cpp_monster_layout_save(filename)); }
int monster_layout_load(const char *filename) { RG_TRACE_ONLY(&M, MS_LAYOUT_LOAD, cpp_monster_layout_load(filename)); }
void cmd_load_mlayout() { RG_TRACE_ONLY(&M, MS_CMD_LOAD_MLAYOUT, cpp_cmd_load_mlayout()); }
void cmd_save_mlayout() { RG_TRACE_ONLY(&M, MS_CMD_SAVE_MLAYOUT, cpp_cmd_save_mlayout()); }
void cmd_all_multi_levels() { RG_TRACE_ONLY(&M, MS_CMD_ALL_MULTI_LEVELS, cpp_cmd_all_multi_levels()); }
void cmd_Multi_path_type() { RG_TRACE_ONLY(&M, MS_CMD_MULTI_PATH_TYPE, cpp_cmd_Multi_path_type()); }
#endif // RUST_MP_SHARED_CHECK
#endif // MP_SHARED_DIFFTEST

#ifdef RUST_MP_STUB_RETIRED
#include "engine/rust/startup_rust.h"
STARTUP_SLOT(mp_stub)
#endif

#endif // RUST_MP_SHARED

#if defined(RUST_MP_SHARED) && defined(RUST_MP_STUB_RETIRED)   // the start-up slot of Rust data stays in its place in the link order
#include "engine/rust/startup_rust.h"
STARTUP_SLOT(mp_stub)
#endif
