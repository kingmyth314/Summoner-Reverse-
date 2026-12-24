// The Rust port, round 6 (docs/future/rust-port.md, 2026-12-16): the glue of the module harness (modern/agent.cpp and
// modern/repro.cpp, the test harness) for tools/link-build.mjs --rust / --rust-check. Empty without RUST_HARNESS. Not
// original code. Notes: src/rust/notes/harness.md.
//
// Under RUST_HARNESS the C++ harness stays compiled, its four entry points renamed cpp_modern_* (agent.cpp, repro.cpp),
// and this file defines the public names. [Debug] RustHarness picks the side at start (default 1 under --rust since
// 2026-12-17, after round 7's 185 scenarios were trace-identical under 0 and 1; round 6 had default 0; 2 under
// --rust-check):
//   0  the C++ harness (agent mode and the state trace), as without RUST_HARNESS;
//   1  the Rust harness (src/rust/pathfinding/src/harness.rs): agent mode, frame mode, the state trace;
//   2  the C++ harness, and the Rust trace written beside the C++ one (<trace>.rs) from the same frames: the trace
//      check (both sides read the same state at the same moment; the files must be equal but for "# cost" lines).
//      Frame mode's line expansion is compared too (agent.cpp calls rs_harness_expand_check for each script line).
// --rust-check makes 2 the default.
// Round 15 (2026-12-23, src/rust/notes/harness_r15.md): rand / srand, the save screen's clock, the file dates and the planted crash
// follow the same key (repro_host.rs, RUST_REPRO_HOST); until this file tells the Rust the side, both rands run in step.
// Under RUST_HARNESS_RETIRED (link-build --retire harness) there is no C++ harness: always 1.
//
// The data stays C++'s: the Rust reads it through rs_harness_fields[] (include/engine/rust/harness_rust.h) and calls
// the game through the harness_* shims below. Numbers are formatted in Rust (cfmt.rs, since
// round 15), byte for byte as the C runtime calls the C++ makes (tools/rust-format-difftest.mjs).
#if defined(RUST_HARNESS) && !defined(RUST_HARNESS_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <stddef.h>
#include <type_traits>
#include "modern/modern.h"
#include "modern/repro_rand.h"
#include "../../summonerfix/keynames.h"
#include "vsdk/os/os.h"
#include "vsdk/os/key.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/math/vector.h"
#include "vsdk/math/matrix.h"
#include "summoner/summoner.h"
#include "summoner/interface/interface.h"
#include "summoner/player/player.h"
#include "summoner/level_info.h"
#include "summoner/gameplay.h"
#include "summoner/gametarget.h"
#include "summoner/interface/new_buysell.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/objects/items.h"
#include "engine/camera/camera.h"
#include "engine/ai/ai.h"
#include "engine/ai/pathfinding.h"
#include "engine/combat/combat.h"
#include "engine/spells/spells.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/rendering/levelrender.h"
#include "engine/s3d/s3d.h"
#include "levelscripts/level_scripts.h"
#include "levelscripts/savegame.h"
#include "levelscripts/script_internal.h"
#include "levelscripts/conversation.h"
#include "engine/ai/unnamed_avoidance_0x4a6710.h"
#include "experimental/experimental.h"
#include "engine/rust/harness_rust.h"

extern int dialogue_mode;                // 0x5bc48c new_dialogue.cpp
extern container *pickup_container;      // 0x5c3b6c new_pickup.cpp

// ---- the field table ----
template <class T, bool E = std::is_enum<T>::value> struct hk_int { static const int k = std::is_signed<T>::value ? HK_INT : HK_UINT; };
template <class T> struct hk_int<T, true> { static const int k = std::is_signed<typename std::underlying_type<T>::type>::value ? HK_INT : HK_UINT; };
template <class T> constexpr int hk_kind()
{
    typedef typename std::remove_cv<T>::type U;
    return std::is_same<U, bool>::value ? HK_BOOL
         : std::is_same<U, float>::value ? HK_F32
         : std::is_same<U, double>::value ? HK_F64
         : std::is_pointer<U>::value ? HK_PTR
         : (std::is_integral<U>::value || std::is_enum<U>::value) ? hk_int<U>::k
         : HK_OTHER;
}
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
#define HL_F(N, T, M) { #N, (long long)offsetof(T, M), (int)sizeof(((T *)0)->M), hk_kind<std::remove_reference<decltype(((T *)0)->M)>::type>() },
#define HL_G(N, X) { #N, (long long)(size_t)&(X), (int)sizeof(X), hk_kind<std::remove_reference<decltype(X)>::type>() },
#define HL_S(N, T) { #N, (long long)sizeof(T), 0, HK_CONST },
#define HL_K(N, V) { #N, (long long)(V), 0, HK_CONST },
extern "C" const harness_field rs_harness_fields[] = { HARNESS_FIELDS(HL_F, HL_G, HL_S, HL_K) };
#pragma clang diagnostic pop
extern "C" const int rs_harness_field_count = (int)(sizeof rs_harness_fields / sizeof rs_harness_fields[0]);

// ---- the side ----
#ifdef RUST_HARNESS_RETIRED
static int side() { return 1; }
void modern_agent_init() { rs_harness_agent_init(); }
void modern_agent_frame(int frame) { rs_harness_agent_frame(frame); }
void modern_repro_init() { rs_harness_repro_init(0); }
void modern_repro_flush() { rs_harness_repro_flush(); }
#else
static int harness_side;   // 0 C++, 1 Rust, 2 C++ with the Rust trace beside
extern "C" void rs_repro_host_side(int side);       // repro_host.rs: the side of rand, the clock, the planted crash
extern "C" int rs_repro_host_report(char *line, int cap);   // what RustHarness=2 compared of them
void cpp_modern_agent_init();
void cpp_modern_agent_frame(int frame);
void cpp_modern_repro_init();
void cpp_modern_repro_flush();
// repro.cpp (RUST_HARNESS): the dual trace's hooks
extern void (*harness_dual_tick_hook)(int frame);
extern void (*harness_dual_epoch_hook)();
extern "C" int harness_expand_check_on;

static int side()
{
    static int read;
    if (!read) {
        read = 1;
#ifdef RUST_HARNESS_CHECK
        harness_side = modern_host() ? modern_ini_int("Debug", "RustHarness", 2) : 0;
#else
        harness_side = modern_host() ? modern_ini_int("Debug", "RustHarness", 1) : 0;
#endif
        if (harness_side < 0 || harness_side > 2)
            harness_side = 0;
        rs_repro_host_side(harness_side);
    }
    return harness_side;
}

void modern_agent_init()
{
    if (side() == 1)
        rs_harness_agent_init();
    else
        cpp_modern_agent_init();
}
void modern_agent_frame(int frame)
{
    if (side() == 1)
        rs_harness_agent_frame(frame);
    else
        cpp_modern_agent_frame(frame);
}
void modern_repro_init()
{
    int s = side();
    if (s == 1) {
        rs_harness_repro_init(0);
    } else {
        cpp_modern_repro_init();
        if (s == 2) {
            rs_harness_repro_init(1);
            harness_dual_tick_hook = rs_harness_dual_tick;
            harness_dual_epoch_hook = rs_harness_dual_epoch;
            harness_expand_check_on = 1;
        }
    }
    if (s)
        modern_log("rust harness: RustHarness=%d (%s)", s, s == 1 ? "the Rust harness" : "the C++ harness, the Rust trace beside it");
}
void modern_repro_flush()
{
    if (side() != 0)
        rs_harness_repro_flush();
    if (side() != 1)
        cpp_modern_repro_flush();
}
#endif // RUST_HARNESS_RETIRED

// The counters (harness.rs's C_* slots): logged at exit and every 5 s while the Rust runs.
static const char *const counter_names[] = { "trace frames", "dumps", "script event frames", "agent scripts",
                                             "commands", "frame-mode lines", "expand checks", "expand differences",
                                             "game-thread calls" };
static void report(const char *when)
{
    if (!side())
        return;
    char line[512];
    int n = _snprintf(line, sizeof line, "rust harness: %s:", when);
    for (int i = 0; i < 9 && n > 0 && n < (int)sizeof line; i++)
        n += _snprintf(line + n, sizeof line - n, "%s %s %llu", i ? "," : "", counter_names[i], rs_harness_counters[i]);
    line[sizeof line - 1] = 0;
    exp_log("%s", line);
#ifndef RUST_HARNESS_RETIRED
    if (rs_repro_host_report(line, sizeof line))
        exp_log("rust harness: %s: %s", when, line);
#endif
}
static void report_at_exit() { report("at exit"); }
void rust_harness_frame()
{
    static DWORD last;
    static bool first = true;
    if (first) {
        first = false;
        atexit(report_at_exit);
        last = GetTickCount();
    }
    if (side() && GetTickCount() - last >= 5000) {
        last = GetTickCount();
        report("5 s");
    }
}
void rust_harness_level_loaded() {}

// ---- the shims (the Rust's calls out; C++ names, member functions, header inlines) ----
extern "C" {
void harness_log(const char *s) { modern_log("%s", s); }
int harness_host() { return modern_host(); }
int harness_ini_int(const char *sec, const char *key, int def) { return modern_ini_int(sec, key, def); }
void harness_ini_str(const char *sec, const char *key, const char *def, char *out, int size) { modern_ini_str(sec, key, def, out, size); }
const char *harness_dir() { return modern_dir(); }
void *harness_sum_va(unsigned int addr) { return modern_sum_va(addr); }
int harness_key_parse(const char *s) { return KeyParse(s); }
void harness_key_mark_raw(int code, int down) { modern_key_mark_raw(code, down); }
void harness_mouse_mark_button(int b, int down) { mouse_mark_button(b, down != 0); }
void harness_set_cursor(int x, int y) { modern_set_agent_cursor(x, y); }
void harness_get_cursor(int *x, int *y) { modern_get_agent_cursor(x, y); }
void harness_request_capture(const char *path, int full) { modern_request_capture(path, full != 0); }
int harness_capture_pending() { return modern_capture_pending(); }
void harness_agent_speed(int on) { modern_keys_agent_speed(on != 0); }
#ifndef RUST_HARNESS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
HWND harness_main_wnd() { return os_get_main_wnd(); }
void harness_add_msg_handler(void (*h)(UINT, WPARAM, LPARAM)) { os_add_msg_handler(h); }
#endif
int harness_is_living(obj *o) { return o->is_living(); }
int harness_door_is_open(door_info *d, float f) { return door_is_open(d, f); }
int harness_door_set_open(lobj *l) { return door_set_open(l, -1.0f, true, true); }
#ifndef RUST_HARNESS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void harness_door_set_closed(lobj *l) { door_set_closed(l); }
#endif
void harness_teleport(const vector3 *p, int layer)
{
    vector3 v = *p;
    party_teleport_to(&v, layer);
}
#ifndef RUST_HARNESS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
navpoint *harness_navpoint_find(const char *name) { return navpoint_find(name); }
void harness_change_level(const char *name, const char *script) { game_change_level(name, (void *)script); }
void harness_set_state(int s) { gameseq_set_state(s); }
#endif
int harness_read_info(const char *file, char *lname, char *sname, char *desc)
{
    int unk = 0;
    float lt = 0.0f;
    return savegame_state.read_info(file, lname, sname, &unk, &lt, desc, 0);
}
#ifndef RUST_HARNESS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
void harness_set_pending_load(const char *file) { savegame_state.set_pending_load(file, 0); }
int harness_level_script_find(const char *name) { return level_script_find(name); }
int harness_level_script_find_index(int level, const char *name) { return level_script_find_index(level, name); }
#endif
void harness_set_flag(int level, const char *name, int v) { savegame_state.set_flag(level, name, v != 0); }
#ifndef RUST_HARNESS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int harness_get_flag(int level, const char *name) { return savegame_state.get_flag(level, name); }
#endif
void harness_epoch() { exp_repro_epoch(); }
#ifndef RUST_HARNESS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
Character *harness_find_character(const char *name) { return script_object_find_character(name); }
int harness_script_object_find(const char *name) { return script_object_find(name); }
#endif
int harness_npc_is_dead(const char *name) { return script_npc_is_dead(name); }
int harness_is_shopkeeper(Character *c) { return level_shopkeeper_find(c->name) != 0; }
void harness_shop_open(Character *c)
{
    shop_set_shopkeeper_from_char(c);
    interface_set_screen(7, NULL);
}
void harness_summon(Character *c, const vector3 *pos, int layer, int spell)
{
    vector3 p = *pos;
    summon_create(c, &p, layer, spell, -1);
}
#ifndef RUST_HARNESS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int harness_knock(Character *c, int ms) { return c->ai.knock_down_local(ms); }
#endif
void harness_add_hp(Character *c, float v) { c->add_hp(v, -1, 0, false); }
Character *harness_join(const char *name, int level) { return party_member_join(name, level, false, true, -1); }
#ifndef RUST_HARNESS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int harness_xp_for_level(int level) { return xp_for_level(level); }
void harness_add_xp(Character *c, int xp) { c->add_xp(xp, true, false); }
void harness_talk_to(Character *c) { player_talk_to(c); }
#endif
void harness_open_container(container *c)
{
    pickup_container = c;
    interface_set_screen(4, &pickup_container);
}
int harness_use_item(Character *ch, party_inventory_entry *e, int handle, const vector3 *point, int layer)
{
    if (point) {
        vector3 p = *point;
        return character_use_inventory_item(ch, e, handle, &p, layer);
    }
    return character_use_inventory_item(ch, e, handle, NULL, layer);
}
#ifndef RUST_HARNESS_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int harness_item_type_find(const char *name) { return item_type_find(name); }
#endif
void harness_get_rand(unsigned *state, unsigned *calls)
{
    repro_rand_state s;
    repro_rand_get(&s);
    *state = s.holdrand;
    *calls = s.calls;
}
void *harness_script_cutscene_done() { return (void *)script_cutscene_done; }
int harness_bits(int which, const void *p)
{
    const spell_effect *e = (const spell_effect *)p;
    const cutscene_saved_actor *a = (const cutscene_saved_actor *)p;
    switch (which) {
    case HB_SE_USED: return e->used;
    case HB_SE_SLOT: return e->slot;
    case HB_CSA_SUMMONLIKE: return a->summonlike;
    case HB_CSA_FLAG_20: return a->flag_20;
    case HB_CSA_ALT_TEXTURE: return a->alt_texture;
    case HB_CSA_ACTIVE: return a->active;
    }
    return 0;
}
}

#endif // RUST_HARNESS
