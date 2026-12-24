// The Rust port, round 14, stage 1 (2026-12-22; src/rust/notes/traces_b.md): the glue of the instrument module
// traces_b (modern/sound_trace.cpp, file_trace.cpp, globals_image.cpp, startup_lists.cpp, experimental/repro.cpp) for
// tools/link-build.mjs --rust. Empty without RUST_TRACES_B. Not original code.
//
// The C++ writers stay compiled whole and keep their entry points; under RUST_TRACES_B each entry point also hands its
// event to the Rust writer (src/rust/pathfinding/src/traces_b/) by [Debug] RustTraces: 0 the C++ only (the default),
// 1 the Rust only, 2 both, the Rust file with ".rs" before the extension. experimental/repro.cpp writes no file: its five
// public functions are cpp_exp_repro_* there (the rename below) and defined here: 0 the C++, 1 the Rust, 2 the C++ and
// the Rust beside it on the same call, comparing (agent\reprocheck.txt).
//
// This file gives the Rust: the layout table (the C++'s offsetof / sizeof and the data's addresses, in the order of
// traces_b/layout.rs), the host's settings and log, and the game functions it calls by their C++ names.
#if defined(RUST_TRACES_B) && !defined(RUST_TRACES_B_RETIRED)   // retired: src/rust/pathfinding/src/rewire/ and link-build's aliases

#include <windows.h>
#include <tlhelp32.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stddef.h>
#include "modern/modern.h"
#include "modern/repro_time.h"
#include "modern/ds_shims.h"
#include "experimental/experimental.h"
#include "vsdk/vfile/file.h"
#include "vsdk/snd/snd.h"
#include "vsdk/snd/ds.h"
#include "vsdk/os/os.h"
#include "vsdk/os/key.h"
#include "vsdk/os/timestamp.h"
#include "vsdk/os/frametime.h"
#include "vsdk/os/console.h"
#include "vsdk/os/cmdline.h"
#include "vsdk/ui/window.h"
#include "summoner/summoner.h"
#include "levelscripts/savegame.h"
#include "engine/objects/items.h"
#include "engine/spells/spells.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/gamesound/gamesound.h"
#include "vsdk/localize/localize.h"
#include "levelscripts/level_scripts.h"

extern CmdLineParam cmdline_param_port;   // game/summoner.cpp
extern bool loading_screen_active;        // 0x609fbc (summoner/gameplay.h)
extern float interface_pulse_time;        // 0x58bdc4 (summoner/interface/interface.h)

#pragma clang diagnostic ignored "-Winvalid-offsetof"   // ui_window and CmdLineParam are classes; their offsets are fixed
#define OFS(type, member) ((long long)offsetof(type, member))
#define SZ(x) ((long long)sizeof(x))
#define AD(x) ((long long)(size_t)(x))
#define MARK(g) (0x7b000000ll + (g))

extern "C" {

// The rows of traces_b/layout.rs, in its order.
extern const long long tb_layout[] = {   // (extern: a const has internal linkage in C++)
    // 0: the sound records
    AD(sounds), SND_MAX_SOUNDS, SZ(snd_sound), OFS(snd_sound, name), SZ(((snd_sound *)0)->name), MARK(0),
    // 1: savegame_state
    AD(&savegame_state), OFS(savegame, buffer), OFS(savegame, used), OFS(savegame, header), OFS(savegame, thumbnail),
    OFS(savegame, visit_counts), OFS(savegame, levels), SZ(savegame_level_data), OFS(savegame_level_data, data),
    OFS(savegame_level_data, size), OFS(savegame, conversations), SZ(savegame_section), OFS(savegame_section, data),
    OFS(savegame_section, size), SAVEGAME_NUM_LEVELS, SAVEGAME_NUM_SLOTS,
    OFS(savegame, items), OFS(savegame, inventory), OFS(savegame, living), OFS(savegame, camera), OFS(savegame, item_objects),
    OFS(savegame, quest_flags), OFS(savegame, level_item_hashes), OFS(savegame, two_stage), OFS(savegame, map_labels),
    OFS(savegame, hot_buttons), MARK(1),
    // 2: item_types
    AD(item_types), AD(&num_item_types), MAX_ITEM_TYPES, SZ(ItemType), OFS(ItemType, name), OFS(ItemType, model),
    OFS(ItemType, mesh), OFS(ItemType, animation), OFS(ItemType, skill_mods), OFS(ItemType, resist_mods),
    OFS(ItemType, stat_mods), OFS(ItemType, charge_effect), OFS(ItemType, kind), OFS(ItemType, armour_textures),
    SZ(((ItemType *)0)->armour_textures[0][0][0]), OFS(ItemType, weapon_triggered_effect), OFS(ItemType, armour_triggered_effect),
    OFS(ItemType, description), SZ(item_mod), SZ(item_stat_mod), SZ(item_charge_effect), SZ(item_triggered_effect), MARK(2),
    // 3: materials, experience, music, strings
    AD(materials), MAX_MATERIALS, SZ(material), AD(xp_level_table), NUM_XP_LEVELS, SZ(xp_level),
    AD(music_tracks), AD(&num_music_tracks), MAX_MUSIC_TRACKS, SZ(music_track), OFS(music_track, name), OFS(music_track, filename),
    AD(localize_strings), MARK(3),
    // 4: spells and sound_ref
    AD(spells), MAX_SPELLS, SZ(spell_info), OFS(spell_info, name), OFS(spell_info, cast_effect), OFS(spell_info, cast_sound),
    OFS(spell_info, hit_effect), OFS(spell_info, hit_sound), OFS(spell_info, preloaded_hit_effect), OFS(spell_info, misc_effect),
    OFS(spell_info, misc_sound), OFS(spell_info, banish_effect), OFS(spell_info, banish_sound), OFS(sound_ref, name),
    OFS(sound_ref, handle), MARK(4),
    // 5: char_infos and move_info
    AD(char_infos), AD(&num_char_infos), SZ(char_info), OFS(char_info, name), OFS(char_info, portrait), OFS(char_info, texture_effect),
    OFS(char_info, vfx), OFS(char_info, alert_sound), OFS(char_info, prop_tags), OFS(char_info, cast_spells), OFS(char_info, light_pos),
    OFS(char_info, alt_textures), OFS(char_info, alt_parent), OFS(char_info, moves), AD(charinfo_cast_spells),
    OFS(alt_texture_set, name), SZ(move_info), OFS(move_info, action), OFS(move_info, anim_file), OFS(move_info, anim),
    OFS(move_info, sound), OFS(move_info, next), OFS(move_info, hit_tag), OFS(move_info, effect), MARK(5),
    // 6: level_script_table
    AD(level_script_table), NUM_LEVEL_SCRIPTS, SZ(level_script_info), OFS(level_script_info, name), OFS(level_script_info, init),
    OFS(level_script_info, frame), OFS(level_script_info, leave), OFS(level_script_info, use), OFS(level_script_info, unused14),
    OFS(level_script_info, action), OFS(level_script_info, music), OFS(level_script_info, flag_hashes),
    OFS(level_script_info, int_hashes), OFS(level_script_info, float_hashes), OFS(level_script_info, num_flags),
    OFS(level_script_info, num_ints), OFS(level_script_info, num_floats), MARK(6),
    // 7: the start-up lists
    AD(&cmdline_param_port), OFS(CmdLineParam, next), OFS(CmdLineParam, prev), OFS(CmdLineParam, name), OFS(CmdLineParam, help),
    OFS(CmdLineParam, name_found), OFS(CmdLineParam, has_argument), AD(Console_commands), AD(&current_command_count),
    OFS(console_command, name), OFS(console_command, description), OFS(console_command, callback), AD(&ui_window_sentinel),
    OFS(ui_window, next), OFS(ui_window, prev), OFS(ui_window, id), MARK(7),
    // 8: repro's game globals
    AD(&loading_screen_active), AD(&interface_pulse_time), AD(&milliseconds_unpaused), AD(&Timestamp_ticker),
    AD(&Timestamp_realtime_ticker), AD(&is_main_wnd_active), MARK(8),
};
extern const int tb_layout_count = (int)(sizeof tb_layout / sizeof tb_layout[0]);

// The sizes the Rust copies assume.
static_assert(sizeof(bool) == 1, "bool");
static_assert(sizeof(((CmdLineParam *)0)->name_found) == 1 && sizeof(((CmdLineParam *)0)->has_argument) == 1, "cmdline bools");
static_assert(sizeof(((ui_window *)0)->id) == 4, "ui_window id");
static_assert(sizeof(((move_info *)0)->anim) == 4 && sizeof(((sound_ref *)0)->handle) == 4, "move_info");
static_assert(sizeof(move_info) <= 0x200, "move_info copy");

// ---- the host and the game, by their C++ names -------------------------------------------------------------------
int tb_host() { return modern_host() ? 1 : 0; }
int tb_ini_int(const char *sec, const char *key, int def) { return modern_ini_int(sec, key, def); }
void tb_ini_str(const char *sec, const char *key, const char *def, char *out, int size) { modern_ini_str(sec, key, def, out, size); }
const char *tb_dir() { return modern_dir(); }
void tb_log(const char *s) { modern_log("%s", s); }
void tb_exp_log(const char *s) { exp_log("%s", s); }
#ifndef RUST_TRACES_B_RETIRED   // tools/glue-rewire.mjs: retired, the Rust calls the target's Rust directly
int tb_exp_ini_int(const char *sec, const char *key, int def) { return exp_ini_int(sec, key, def); }
int tb_exp_ini_string(const char *sec, const char *key, const char *def, char *out, int n) { return exp_ini_string(sec, key, def, out, n); }
int tb_ds_get_channel(int sig) { return ds_get_channel(sig); }
void tb_os_seed_random(int seed) { os_seed_random(seed); }
void tb_key_flush() { key_flush(); }
#endif
void tb_call_tick_hook(int frame) { if (exp_repro_tick_hook) exp_repro_tick_hook(frame); }
void tb_call_epoch_hook() { if (exp_repro_epoch_hook) exp_repro_epoch_hook(); }

// RustTraces=2's globals image (modern/globals_image.cpp): the two pictures are taken one after the other, so the process's
// other threads (the agent's, the keys', the sound timer's, the loader's at WinMain) are stopped for both: they wrote into the
// image and loaded modules between the two on 2026-12-22 (the smoke of 68a98356). The process heap is locked first, so that
// no stopped thread holds it (both pictures allocate their region lists from it); the heap lock is the owner's to re-enter.
static HANDLE tb_frozen[512];
static int tb_nfrozen;
void tb_freeze(int on)
{
    HANDLE heap = GetProcessHeap();
    if (on) {
        HeapLock(heap);
        DWORD me = GetCurrentThreadId(), pid = GetCurrentProcessId();
        HANDLE s = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if (s != INVALID_HANDLE_VALUE) {
            THREADENTRY32 te;
            te.dwSize = sizeof te;
            for (BOOL ok = Thread32First(s, &te); ok; ok = Thread32Next(s, &te)) {
                if (te.th32OwnerProcessID != pid || te.th32ThreadID == me || tb_nfrozen >= 512)
                    continue;
                HANDLE h = OpenThread(THREAD_SUSPEND_RESUME, FALSE, te.th32ThreadID);
                if (!h)
                    continue;
                if (SuspendThread(h) != (DWORD)-1)
                    tb_frozen[tb_nfrozen++] = h;
                else
                    CloseHandle(h);
            }
            CloseHandle(s);
        }
    } else {
        for (int i = 0; i < tb_nfrozen; i++) {
            ResumeThread(tb_frozen[i]);
            CloseHandle(tb_frozen[i]);
        }
        tb_nfrozen = 0;
        HeapUnlock(heap);
    }
}

// [Debug] RustTraces (0, 1, 2; modern/host.cpp reads it once in modern_host_init). Under --retire traces_b
// (RUST_TRACES_B_RETIRED) the C++ writers are not in the exe: always 1, the Rust writers alone (under their usual keys).
int tb_rust_traces()
{
#ifdef RUST_TRACES_B_RETIRED
    return 1;
#else
    return modern_rust_traces();
#endif
}

// ---- the writers' entry points (the C++ writers' are cpp_*) ------------------------------------------------------
void rs_tb_ft_file_open(int slot, const char *full_path);
void rs_tb_ft_file_write(int slot, const void *buf, int len);
void rs_tb_ft_file_close(int slot);
void rs_tb_ft_table_open(const char *name, const char *text, int size);
void rs_tb_ft_frame();
void rs_tb_snd_frame();
void rs_tb_startup_lists();
}   // extern "C"

void cpp_modern_ft_file_open(int slot, const char *full_path);
void cpp_modern_ft_file_write(int slot, const void *buf, int len);
void cpp_modern_ft_file_close(int slot);
void cpp_modern_ft_table_open(const char *name, const char *text, int size);
void cpp_modern_file_trace_frame();
void cpp_modern_sound_trace_frame();
void cpp_modern_globals_image_winmain();
void cpp_modern_globals_image_frame();
void cpp_modern_startup_lists_winmain();

// Under --retire traces_b the C++ writers' calls are left out (TB_CPP).
#ifdef RUST_TRACES_B_RETIRED
#define TB_CPP(x) do { } while (0)
extern "C" {
int  rs_tb_gi_open();
void rs_tb_gi_take_winmain();
int  rs_tb_gi_frame_mark();
void rs_tb_gi_take_init();
void rs_tb_gi_close();
void rs_tb_gi_log(int point);
}
#else
#define TB_CPP(x) x
#endif

// The file trace: the Rust writer first (under 1 or 2), then the C++ (it opens no file under 1, but File::close's date stamp
// for repeatable runs is in its close).
void modern_ft_file_open(int slot, const char *full_path)
{
    if (tb_rust_traces() != 0)
        rs_tb_ft_file_open(slot, full_path);
    TB_CPP(cpp_modern_ft_file_open(slot, full_path));
}
void modern_ft_file_write(int slot, const void *buf, int len)
{
    if (tb_rust_traces() != 0)
        rs_tb_ft_file_write(slot, buf, len);
    TB_CPP(cpp_modern_ft_file_write(slot, buf, len));
}
void modern_ft_file_close(int slot)
{
    if (tb_rust_traces() != 0)
        rs_tb_ft_file_close(slot);
#ifdef RUST_TRACES_B_RETIRED
    // file_trace.cpp's first line, not the writer's: a file written in a repeatable run gets the fixed clock's date.
    if (slot >= 0 && slot < FILE_MAX_OPEN && (file_slots[slot].mode & FILE_WRITE))
        modern_repro_stamp(file_slots[slot].fp);
#else
    cpp_modern_ft_file_close(slot);
#endif
}
void modern_ft_table_open(const char *name, const char *text, int size)
{
    if (tb_rust_traces() != 0)
        rs_tb_ft_table_open(name, text, size);
    TB_CPP(cpp_modern_ft_table_open(name, text, size));
}
void modern_file_trace_frame()
{
    if (tb_rust_traces() != 0)
        rs_tb_ft_frame();
    TB_CPP(cpp_modern_file_trace_frame());
}
// The sound trace: the wrappers (sound_trace.cpp) hand each call to both writers; the frame end here.
void modern_sound_trace_frame()
{
#ifdef RUST_TRACES_B_RETIRED
    ds_trace_frame();                 // the device log's flush (modern/ds_shims.cpp), the C++ frame end's first line
#else
    cpp_modern_sound_trace_frame();   // the C++ writer's frame end, and the device log's (ds_trace_frame)
#endif
    if (tb_rust_traces() != 0)
        rs_tb_snd_frame();
}
// The globals image: the two writers' order under 2 needs the C++ writer's internals, so it is in globals_image.cpp.
#ifdef RUST_TRACES_B_RETIRED
void modern_globals_image_winmain()
{
    if (rs_tb_gi_open()) {
        rs_tb_gi_take_winmain();
        rs_tb_gi_log(0);
    }
}
void modern_globals_image_frame()
{
    if (rs_tb_gi_frame_mark()) {
        rs_tb_gi_take_init();
        rs_tb_gi_close();
        rs_tb_gi_log(1);
    }
}
#else
void modern_globals_image_winmain() { cpp_modern_globals_image_winmain(); }
void modern_globals_image_frame() { cpp_modern_globals_image_frame(); }
#endif
void modern_startup_lists_winmain()
{
    if (tb_rust_traces() != 0)
        rs_tb_startup_lists();
    if (tb_rust_traces() != 1)
        TB_CPP(cpp_modern_startup_lists_winmain());
}

extern "C" {
// ---- experimental/repro.cpp's public functions --------------------------------------------------------------------
int rs_tb_rp_game_seed(int drive, int cpp);
int rs_tb_rp_clock_on(int drive, int cpp);
int rs_tb_rp_timer_get(int drive, int scale, int cpp);
unsigned int rs_tb_rp_time_ms(int drive, unsigned int cpp);
int rs_tb_rp_frame_done(int drive, float reported, int *ms, int cpp);
void rs_tb_rp_tick(int drive);
void rs_tb_rp_epoch(int drive);

}   // extern "C"

// Under --retire traces_b the Rust drives always (repro.cpp keeps only the data).
#ifdef RUST_TRACES_B_RETIRED
int exp_repro_game_seed() { return rs_tb_rp_game_seed(1, 0); }
int exp_repro_clock_on() { return rs_tb_rp_clock_on(1, 0); }
int exp_repro_timer_get(int scale) { return rs_tb_rp_timer_get(1, scale, 0); }
unsigned int exp_repro_time_ms() { return rs_tb_rp_time_ms(1, 0); }
bool exp_repro_frame_done(float reported, int *ms) { return rs_tb_rp_frame_done(1, reported, ms, 0) != 0; }
void exp_repro_tick() { rs_tb_rp_tick(1); }
void exp_repro_epoch() { rs_tb_rp_epoch(1); }
#else
int cpp_exp_repro_game_seed();
int cpp_exp_repro_clock_on();
int cpp_exp_repro_timer_get(int scale);
unsigned int cpp_exp_repro_time_ms();
bool cpp_exp_repro_frame_done(float reported, int *ms);
void cpp_exp_repro_tick();
void cpp_exp_repro_epoch();

int exp_repro_game_seed()
{
    int m = tb_rust_traces();
    if (m == 1)
        return rs_tb_rp_game_seed(1, 0);
    int r = cpp_exp_repro_game_seed();
    return m == 2 ? rs_tb_rp_game_seed(0, r) : r;
}
int exp_repro_clock_on()
{
    int m = tb_rust_traces();
    if (m == 1)
        return rs_tb_rp_clock_on(1, 0);
    int r = cpp_exp_repro_clock_on();
    return m == 2 ? rs_tb_rp_clock_on(0, r) : r;
}
int exp_repro_timer_get(int scale)
{
    int m = tb_rust_traces();
    if (m == 1)
        return rs_tb_rp_timer_get(1, scale, 0);
    int r = cpp_exp_repro_timer_get(scale);
    return m == 2 ? rs_tb_rp_timer_get(0, scale, r) : r;
}
unsigned int exp_repro_time_ms()
{
    int m = tb_rust_traces();
    if (m == 1)
        return rs_tb_rp_time_ms(1, 0);
    unsigned int r = cpp_exp_repro_time_ms();
    return m == 2 ? rs_tb_rp_time_ms(0, r) : r;
}
bool exp_repro_frame_done(float reported, int *ms)
{
    int m = tb_rust_traces();
    if (m == 1)
        return rs_tb_rp_frame_done(1, reported, ms, 0) != 0;
    bool r = cpp_exp_repro_frame_done(reported, ms);
    if (m == 2)
        rs_tb_rp_frame_done(0, reported, ms, r ? 1 : 0);
    return r;
}
void exp_repro_tick()
{
    int m = tb_rust_traces();
    if (m == 1) {
        rs_tb_rp_tick(1);
        return;
    }
    // Under 2 the Rust check moves its state first (2) and compares after (0): the C++ tick calls the agent's hook, which
    // can start an epoch or read the clock, and the Rust must answer those calls as the C++ does.
    if (m == 2)
        rs_tb_rp_tick(2);
    cpp_exp_repro_tick();
    if (m == 2)
        rs_tb_rp_tick(0);
}
void exp_repro_epoch()
{
    int m = tb_rust_traces();
    if (m == 1) {
        rs_tb_rp_epoch(1);
        return;
    }
    if (m == 2)
        rs_tb_rp_epoch(2);   // (as the tick: the epoch hook and key_flush run inside the C++ epoch)
    cpp_exp_repro_epoch();
    if (m == 2)
        rs_tb_rp_epoch(0);
}

#endif // RUST_TRACES_B_RETIRED

#endif // RUST_TRACES_B
