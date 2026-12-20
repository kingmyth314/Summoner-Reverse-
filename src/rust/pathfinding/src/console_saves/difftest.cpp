// The differential test of the Rust port's console_saves module (2026-12-20, round 12; src/rust/notes/console_saves.md):
// the ported functions on random states, the C++ reference body (cpp_<name>, the units compiled with
// RUST_CONSOLE_SAVES) against the Rust export (rs_console_saves_<name>, or the glue's execute_command_line, which holds
// the setjmp), with stand-ins for every game function they call. Each stand-in logs its call (an id and its arguments,
// strings by content) and answers from a hash of the case seed and the call's position in the log, so two sides that
// make the same calls in the same order get the same answers. After each side the log, the result, whether it left by
// the console's error jump, the world (the console's parse state and command flags, string_buffer, every command's
// variable, the level effects) and the file cmd_levelchars wrote are kept; the world is written back before the other
// side runs. Built and run by tools/rust-console_saves-difftest.mjs. Not original code; no game files.
//
//   console_saves-difftest.exe CASES SEED OUTDIR
//
// Prints one line per function (calls, differences) and a total; exit code 1 if any case differed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <setjmp.h>
#include <time.h>
extern "C" __declspec(dllimport) void __stdcall Sleep(unsigned long ms);
#include "vsdk/os/console.h"
#include "vsdk/vfile/file.h"
#include "engine/ai/ai.h"
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/characterinfo/characterinfo.h"
#include "engine/effects/fx.h"
#include "summoner/unnamed_cutscene_0x434900.h"
#include "levelscripts/level_scripts.h"
#include "engine/rust/console_saves_rust.h"
#include "engine/rust/engine_misc_rust.h"

// ---- The units' data ---------------------------------------------------------------------------------------------------
extern int ai_frame_update_rate, Ai_attack_point, Ai_offense_point, world_mouse_target_handle;
extern float slowdown_scaler, turn_scaler, camera_zoom_max, mlook_sensitivity;
extern float Gr_far_min, Gr_far_max, Gr_3d_zmult, Gr_3d_zmax;
extern bool Ai_paused, Ai_path_wandering_enabled, Bloodspots, Debug_death, Super_power, Precalc_vis_method;
extern bool Use_turn_anims, Camera_geometry_avoidance, High_lod, Allow_movement_vel_change;
extern Character living_list;   // a data stub of the tool (living_entity.cpp is not linked)
extern int path_root;

// The glue's execute_command_line (renamed by the tool): the Rust side, with its setjmp.
int difftest_glue_execute_command_line(const char *line) __asm__("difftest_glue__Z20execute_command_linePKc");

// ---- The call log and the answers -------------------------------------------------------------------------------------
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
struct log_t {
    int n;
    uint64_t v[LOG_MAX];
};
static log_t *cur_log;
static void lg(uint64_t x)
{
    if (cur_log->n < LOG_MAX)
        cur_log->v[cur_log->n++] = x;
}
static uint64_t sh(const char *s)
{
    if (!s)
        return 0x5a5a;
    uint64_t h = 1469598103934665603ull;
    for (; *s; s++)
        h = (h ^ (unsigned char)*s) * 1099511628211ull;
    return h;
}
static void call(int id) { lg(0x1000 + id); call_no++; }

// ---- The stand-ins ------------------------------------------------------------------------------------------------------
static Character *chars[8];
static char_info infos[8];
static char outdir[512];

void print_to_console(const char *text, int flags) { call(1); lg(sh(text)); lg(flags); }
void load_script(const char *name) { call(2); lg(sh(name)); }
Character *living_from_handle(int handle)
{
    call(3); lg(handle);
    int k = ans_int(1, 4);
    return k == 0 ? NULL : chars[ans_int(2, 8)];
}
int ai_state::set_mode(int mode, int sub) { call(4); lg(mode); lg(sub); return 0; }
void cutscene_play(const char *name) { call(5); lg(sh(name)); }
void cutscene_change_level_for(const char *name) { call(6); lg(sh(name)); }
int fx_create_world(const char *effect, bool flag) { call(7); lg(sh(effect)); lg(flag); return ans_int(1, 1000) - 1; }
char *file_get_full_dir(int path_id, char *out) { call(8); lg(path_id); strcpy(out, outdir); return out; }
extern "C" long long dt_time64(long long *t) __asm__("_time64");
extern "C" long long dt_time64(long long *t)
{
    long long v = 1798718400;
    if (t)
        *t = v;
    return v;
}
// engine_misc's public tokenizer names (console.cpp compiled with RUST_ENGINE_MISC): its C++ bodies.
void engine_misc_set_command_line(char *line) { cpp_engine_misc_set_command_line(line); }
void engine_misc_get_token() { cpp_engine_misc_get_token(); }
// The public names of the ported functions: the C++ bodies (callbacks, nested calls), as nested calls in the game's
// check build.
void process_command(int t) { cpp_process_command(t); }
int execute_command_line(const char *line) { return cpp_execute_command_line(line); }
#define PUB(n) void n() { cpp_##n(); }
PUB(cmd_script) PUB(cmd_ai_state) PUB(cmd_pause_ai) PUB(cmd_ai_wander) PUB(cmd_ai_frame_update_rate) PUB(cmd_slowdown_scaler)
PUB(cmd_attack_point) PUB(cmd_offense_point) PUB(cmd_levelchars) PUB(cmd_bloodspots) PUB(cmd_death) PUB(cmd_Super_power)
PUB(cmd_precalc_vis_method) PUB(cmd_Turn_anims) PUB(cmd_turn_scaler) PUB(cmd_geom_avoid) PUB(cmd_mlook_sensitivity)
PUB(cmd_zoom_limit) PUB(cmd_play_cutscene) PUB(cmd_play_and_load_cutscene) PUB(cmd_high_lod) PUB(cmd_far_min)
PUB(cmd_far_max) PUB(cmd_zmult) PUB(cmd_zmax) PUB(cmd_movement_vel_change) PUB(level_create_world_effects)
// Stand-ins the glue's other code refers to.
extern "C" void exp_log(const char *, ...) {}

// ---- The functions under test ---------------------------------------------------------------------------------------------
struct fn_t {
    const char *name;
    void (*rs)();
    void (*cpp)();
};
#define FN(n) { #n, rs_console_saves_##n, cpp_##n }
static const fn_t cmds[] = {
    FN(cmd_script), FN(cmd_ai_state), FN(cmd_pause_ai), FN(cmd_ai_wander), FN(cmd_ai_frame_update_rate),
    FN(cmd_slowdown_scaler), FN(cmd_attack_point), FN(cmd_offense_point), FN(cmd_levelchars), FN(cmd_bloodspots),
    FN(cmd_death), FN(cmd_Super_power), FN(cmd_precalc_vis_method), FN(cmd_Turn_anims), FN(cmd_turn_scaler),
    FN(cmd_geom_avoid), FN(cmd_mlook_sensitivity), FN(cmd_zoom_limit), FN(cmd_play_cutscene),
    FN(cmd_play_and_load_cutscene), FN(cmd_high_lod), FN(cmd_far_min), FN(cmd_far_max), FN(cmd_zmult), FN(cmd_zmax),
    FN(cmd_movement_vel_change), FN(level_create_world_effects),
};
enum { T_PROCESS_COMMAND, T_EXECUTE_COMMAND_LINE, T_CMD0 };
static const int N_CMDS = (int)(sizeof cmds / sizeof cmds[0]);

// ---- The world ----------------------------------------------------------------------------------------------------------
static console_saves_console_vars cv;
struct range {
    void *p;
    size_t n;
};
static range world[128];
static int n_world;
static size_t world_bytes;
static void add(void *p, size_t n)
{
    world[n_world].p = p;
    world[n_world].n = n;
    n_world++;
    world_bytes += n;
}
static void world_init()
{
    console_saves_console_statics(&cv);
    add(cv.command_line_cursor, sizeof(*cv.command_line_cursor));
    add(cv.token, 128);
    add(cv.token_write_ptr, sizeof(*cv.token_write_ptr));
    add(cv.token_type, sizeof(int));
    add(cv.current_char, 1);
    add(cv.lowercase_token, 128);
    add(&rest_of_command_line, sizeof rest_of_command_line);
    add(original_arg, sizeof original_arg);
    add(next_arg, sizeof next_arg);
    add(&arg_type, sizeof arg_type);
    add(&command_argument_int, sizeof command_argument_int);
    add(&command_argument_float, sizeof command_argument_float);
    add(&calling_a_command_function, sizeof(int));
    add(&doing_help_for_comand, sizeof(int));
    add(&checking_status_for_command, sizeof(int));
    add(&debug_command_prefixed, sizeof(int));
    add(string_buffer, 0x200);
    add(&ai_frame_update_rate, 4); add(&Ai_attack_point, 4); add(&Ai_offense_point, 4);
    add(&slowdown_scaler, 4); add(&turn_scaler, 4); add(&camera_zoom_max, 4); add(&mlook_sensitivity, 4);
    add(&Gr_far_min, 4); add(&Gr_far_max, 4); add(&Gr_3d_zmult, 4); add(&Gr_3d_zmax, 4);
    add(&Ai_paused, 1); add(&Ai_path_wandering_enabled, 1); add(&Bloodspots, 1); add(&Debug_death, 1); add(&Super_power, 1);
    add(&Precalc_vis_method, 1); add(&Use_turn_anims, 1); add(&Camera_geometry_avoidance, 1); add(&High_lod, 1);
    add(&Allow_movement_vel_change, 1);
    add(level_effects, sizeof(level_effect) * MAX_LEVEL_EFFECTS);
    add(&level_effect_count, sizeof level_effect_count);
    add(&current_command_count, sizeof current_command_count);
    add(Console_commands, sizeof(Console_commands));
}
static void world_get(unsigned char *b)
{
    for (int i = 0; i < n_world; i++) {
        memcpy(b, world[i].p, world[i].n);
        b += world[i].n;
    }
}
static void world_set(const unsigned char *b)
{
    for (int i = 0; i < n_world; i++) {
        memcpy(world[i].p, b, world[i].n);
        b += world[i].n;
    }
}

// ---- Random input ---------------------------------------------------------------------------------------------------------
static uint64_t rng;
static uint64_t rnd() { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; return rng; }
static int rndi(int n) { return (int)(rnd() % (uint64_t)n); }
static float rndf() { return (float)(rndi(200001) - 100000) / (float)(1 + rndi(1000)); }

static const char *const words[] = {
    "ai_state", "pause_ai", "ai_wander", "ai_frame_update_rate", "slowdown_scaler", "attack_point", "offense_point",
    "bloodspots", "death", "Super_power", "precalc_vis_method", "Turn_anims", "turn_scaler", "geom_avoid",
    "mlook_sensitivity", "zoom_limit", "play_cutscene", "play_and_load_cutscene", "high_lod", "far_min", "far_max",
    "zmult", "zmax", "movement_vel_change", "script", "levelchars", "nosuchcmd", "ZMAX", "Pause_AI",
    "?", "help", "man", "debug", "DEBUG", "on", "off", "true", "FALSE", "0", "1", "12", "31", "-3", "1.5", ".", "-", "+",
    ",", "0x1f", "0X10", "0xzz", "0x", "1e3", "\"Quoted Arg\"", "\"\"", "\"unterminated", "idle", "_a:b\\c$", "@", "!",
    "3.25.1", "--", "+7", "999999999999", "Foo", "x?y",
};
static void random_line(char *buf, size_t cap, bool start_with_command)
{
    int n = rndi(5);
    buf[0] = 0;
    if (start_with_command) {
        if (rndi(5) == 0)
            strcat(buf, rndi(2) ? "debug " : (rndi(2) ? "? " : "help "));
        strcat(buf, words[rndi(29)]);
    }
    for (int i = 0; i < n; i++) {
        if (buf[0])
            strcat(buf, rndi(6) == 0 ? "\t" : (rndi(8) == 0 ? "  " : " "));
        const char *w = words[rndi((int)(sizeof words / sizeof words[0]))];
        if (strlen(buf) + strlen(w) + 2 < cap)
            strcat(buf, w);
    }
    if (rndi(40) == 0) {   // a long line (execute_command_line refuses 255 and more)
        size_t l = strlen(buf);
        size_t want = 240 + rndi(30);
        // Words of at most 100 characters: the tokenizer's token[128] has no bound (a longer word overruns it in the
        // original too; engine_misc's get_token, not this module).
        int run = 0;
        while (l < want && l + 1 < cap) {
            if (++run > 1 + rndi(100)) {
                buf[l++] = ' ';
                run = 0;
            } else {
                buf[l++] = 'a' + (char)rndi(26);
            }
        }
        buf[l] = 0;
    }
    // A quoted token runs to the closing quote or the end of the line, and token[128] has no bound (the original's
    // overrun too): a line with a quote stays under 120 characters.
    if (strchr(buf, '"') && strlen(buf) >= 120)
        buf[119] = 0;
}

static char line_storage[2][300];
static void random_world(int f)
{
    for (int i = 0; i < 0x200; i++)
        string_buffer[i] = (char)rndi(256);
    calling_a_command_function = rndi(3) ? rndi(2) : rndi(5) - 2;
    doing_help_for_comand = rndi(2);
    checking_status_for_command = rndi(2);
    debug_command_prefixed = rndi(4) == 0;
    command_argument_int = rndi(100) - 50;
    command_argument_float = rndf();
    arg_type = (unsigned)rnd() & 0x7ff;
    ai_frame_update_rate = rndi(40) - 5; Ai_attack_point = rndi(10) - 2; Ai_offense_point = rndi(10) - 2;
    slowdown_scaler = rndf(); turn_scaler = rndf(); camera_zoom_max = rndi(3) ? 1.0f : rndf(); mlook_sensitivity = rndf();
    Gr_far_min = rndf(); Gr_far_max = rndf(); Gr_3d_zmult = rndf(); Gr_3d_zmax = rndf();
    Ai_paused = rndi(2); Ai_path_wandering_enabled = rndi(2); Bloodspots = rndi(2); Debug_death = rndi(2);
    Super_power = rndi(2); Precalc_vis_method = rndi(2); Use_turn_anims = rndi(2); Camera_geometry_avoidance = rndi(2);
    High_lod = rndi(2); Allow_movement_vel_change = rndi(2);
    world_mouse_target_handle = rndi(20) - 1;
    level_effect_count = rndi(MAX_LEVEL_EFFECTS + 1);
    for (int i = 0; i < MAX_LEVEL_EFFECTS; i++) {
        snprintf(level_effects[i].name, sizeof level_effects[i].name, "fx%d_%d", rndi(100), i);
        level_effects[i].handle = rndi(100);
        level_effects[i].flag = rndi(2);
    }
    for (int i = 0; i < 8; i++) {
        infos[i].num_target_points = (short)(rndi(8) - 1);
        infos[i].species = rndi(0xe2);
    }
    // The living list: up to 8 characters.
    int n = rndi(9);
    Character *prev = &living_list;
    for (int i = 0; i < n; i++) {
        prev->live_next = chars[i];
        prev = chars[i];
    }
    prev->live_next = &living_list;
    // The command line the commands parse.
    char *l = line_storage[0];
    random_line(l, 256, false);
    cpp_engine_misc_set_command_line(l);
    (void)f;
}


// =====================================================================================================================
// Phase B: the constructors, the save functions, the file commands, console_printf. Frame objects are stand-ins that
// log their construction and destruction (helper_a's C names and the public constructors log the same id).
// =====================================================================================================================
#include "vsdk/parse/parse.h"
#include "vsdk/os/vstring.h"
#include "vsdk/os/cmdline.h"
#include "summoner/automap.h"
#include "summoner/level_info.h"
#include "summoner/unnamed_worldmap_automap_0x42f1e0.h"
#include "levelscripts/savegame.h"
#include "levelscripts/conversation.h"
#include "vsdk/localize/localize.h"
#define RG_CPP_REF(Ref, p) static_cast<Ref *>(p)
#define FO_REF_STANDIN
#include "engine/rust/file_objects_rust.h"

struct sl_entry_t {
    char filename[0x20];
    int level, script;
    float level_time;
    time_t time;
    char name[0x100];
};
extern sl_entry_t saveload_entries[32];
extern int saveload_scroll_pos, saveload_selected_row;
extern char saveload_name_input[256];
extern bool saveload_save_mode;
extern int savegame_file_version, savegame_thumbnail_bm;
extern float level_time;
extern unsigned char savegame_buffer[SAVEGAME_BUFFER_SIZE];
extern "C" CmdLineParam *console_saves_cmdline_head();
extern "C" bool *console_saves_cmdline_initialized();

static uint64_t obj_id(const void *p);
// File
File::File() { call(40); lg(obj_id(this)); }
File::~File() { call(41); lg(obj_id(this)); }
extern "C" void file_objects_File_ctor(void *p) { new (p) File(); }
extern "C" void file_objects_File_dtor(void *p) { ((File *)p)->~File(); }
int File::open(const char *name, int mode, int path_id)
{
    call(42); lg(obj_id(this)); lg(sh(name)); lg((uint32_t)mode); lg(path_id);
    return ans_int(1, 5) == 0 ? -4 : 0;
}
int File::read(void *buf, int len, int min_ver, int unused)
{
    call(43); lg(obj_id(this)); lg(obj_id(buf)); lg(len); lg(min_ver); lg(unused);
    if (len > 0 && len <= 0x10000)
        for (int i = 0; i < len; i++)
            ((unsigned char *)buf)[i] = (unsigned char)(ans(2) >> (8 * (i & 7)));
    return len;
}
void File::write(const void *buf, int len)
{
    call(44); lg(obj_id(this)); lg(obj_id(buf)); lg(len);
}
void File::write_line(const char *text, int len) { call(45); lg(obj_id(this)); lg(sh(text)); lg(len); }
int File::close() { call(46); lg(obj_id(this)); return ans_int(1, 6) == 0 ? -1 : 0; }
bool File::find(const char *name, int path_id) { call(47); lg(obj_id(this)); lg(sh(name)); lg(path_id); return ans_int(1, 3) != 0; }
int File::Delete(const char *name, int path_id) { call(48); lg(obj_id(this)); lg(sh(name)); lg(path_id); return ans_int(1, 4) == 0 ? -1 : 0; }
int File::make_backup(const char *n, const char *o, int path_id) { call(49); lg(obj_id(this)); lg(sh(n)); lg(sh(o)); lg(path_id); return ans_int(1, 4) == 0 ? -3 : 0; }
// TextFile
static const char *const tf_lines[] = { "#Script: \"default\"", "\t$Label:\t\"Old\"", "#Script: \"intro\"", "", "#End",
                                        "#Script: \"scene2\"", "junk line", "#Endless", "  #End" };
TextFile::TextFile() { call(50); lg(obj_id(this)); }
TextFile::~TextFile() { call(51); lg(obj_id(this)); }
extern "C" void file_objects_TextFile_ctor(void *p) { new (p) TextFile(); }
extern "C" void file_objects_TextFile_dtor(void *p) { ((TextFile *)p)->~TextFile(); }
int TextFile::Open(const char *name, int path_id) { call(52); lg(obj_id(this)); lg(sh(name)); lg(path_id); return ans_int(1, 5) == 0 ? -1 : 0; }
extern "C" int file_objects_TextFile_Open(void *p, const char *name, int path_id) { return ((TextFile *)p)->Open(name, path_id); }
bool TextFile::ReadLine(char *dest, int size)
{
    call(53); lg(obj_id(this)); lg(size);
    int k = ans_int(1, 12);
    if (k >= 9) {
        dest[0] = 0;
        return false;
    }
    snprintf(dest, size, "%s", tf_lines[k]);
    return true;
}
bool TextFile::SkipTo(const char *s, const char *stop) { call(54); lg(obj_id(this)); lg(sh(s)); lg(sh(stop)); return ans_int(1, 2); }
bool TextFile::SkipPast(const char *s, const char *stop) { call(55); lg(obj_id(this)); lg(sh(s)); lg(sh(stop)); return ans_int(1, 4) != 0; }
void TextFile::Expect(const char *s) { call(56); lg(obj_id(this)); lg(sh(s)); }
int TextFile::ParseString(char *dest, int size, char o, char c)
{
    call(57); lg(obj_id(this)); lg(size); lg(o); lg(c);
    snprintf(dest, size, "item%d", ans_int(1, 50));
    return (int)strlen(dest);
}
void TextFile::Close() { call(58); lg(obj_id(this)); }
// TextBuffer
TextBuffer::TextBuffer(char *b, int sz, int lines) { call(60); lg(obj_id(this)); lg(obj_id(b)); lg(sz); lg(lines); buf = b; }
TextBuffer::~TextBuffer() { call(61); lg(obj_id(this)); }
extern "C" void file_objects_TextBuffer_ctor(void *p, char *b, int sz, int lines) { new (p) TextBuffer(b, sz, lines); }
extern "C" void file_objects_TextBuffer_dtor(void *p) { ((TextBuffer *)p)->~TextBuffer(); }
char *TextBuffer::get_text() { call(62); lg(obj_id(this)); return buf; }
void PrintSystemInfo(TextBuffer *tb, int unused, bool test_ram)
{
    call(63); lg(obj_id(tb)); lg(unused); lg(test_ram);
    snprintf(tb->buf, 64, "CPU %d MHz", ans_int(1, 4000));
}
// savegame's other members (ls_core's public names) and the rest
int savegame::read_header(char *l, char *s, int *u, float *t, char *d, int *v)
{
    call(70); lg(obj_id(this)); lg(obj_id(l)); lg(obj_id(s)); lg(obj_id(u)); lg(obj_id(t)); lg(obj_id(d)); lg(obj_id(v));
    int k = ans_int(1, 4);
    if (k == 0)
        return -1;
    snprintf(l, 0x80, "level%d", ans_int(2, 51));
    snprintf(s, 0x20, "script%d", ans_int(3, 7));
    *u = ans_int(4, 100);
    *t = (float)ans_int(5, 100000) / 7.0f;
    snprintf(d, 0x100, "desc %d", ans_int(6, 1000));
    if (v)
        *v = 0x27;
    return k == 1 ? 0 : 1;
}
#define SG_STUB(n, id) int savegame::n() { call(id); lg(obj_id(this)); return ans_int(1, 12) != 0; }
SG_STUB(chunk_stub, 71) SG_STUB(read_items, 72) SG_STUB(read_inventory, 73) SG_STUB(read_living, 74) SG_STUB(read_camera, 75)
SG_STUB(read_item_objects, 76) SG_STUB(read_level_items, 77) SG_STUB(read_two_stage, 78) SG_STUB(read_automap_labels, 79)
SG_STUB(write_thumbnail, 80) SG_STUB(write_items, 81) SG_STUB(write_inventory, 82) SG_STUB(write_living, 83)
SG_STUB(write_camera, 84) SG_STUB(write_item_objects, 85)
#define SG_VOID(n, id) void savegame::n() { call(id); lg(obj_id(this)); }
SG_VOID(clear_buffer, 86) SG_VOID(layout_header, 87) SG_VOID(layout_thumbnail, 88) SG_VOID(layout_level_data, 89)
SG_VOID(layout_inventory, 90) SG_VOID(layout_conversation, 91) SG_VOID(layout_items, 92) SG_VOID(layout_living, 93)
SG_VOID(layout_camera, 94) SG_VOID(layout_item_objects, 95) SG_VOID(layout_quest_flags, 96) SG_VOID(layout_level_items, 97)
SG_VOID(layout_two_stage, 98) SG_VOID(layout_automap_labels, 99) SG_VOID(layout_hot_buttons, 100)
int savegame::write_header(const char *d) { call(101); lg(obj_id(this)); lg(sh(d)); return ans_int(1, 10) != 0; }
int savegame::level_item_add(const char *n) { call(102); lg(obj_id(this)); lg(sh(n)); return 1; }
int savegame::write(const char *f, int u, const char *d) { call(103); lg(obj_id(this)); lg(sh(f)); lg(u); lg(sh(d)); return ans_int(1, 2); }
void CmdLineParam::free_arg() { call(104); lg(obj_id(this)); }
int file_make_path_dirs(int p) { call(105); lg(p); return ans_int(1, 8) == 0; }
void gr_mark_texture_dirty(int bm) { call(106); lg(bm); }
void chain_config_reset_defaults() { call(107); }
void conversation::save_state() { call(108); }
void ui_message_box_show(const char *t, const char *x, int a, int b, int n, char **bt, void (*cb)(int), int fl)
{
    call(109); lg(sh(t)); lg(sh(x)); lg(a); lg(b); lg(n); lg(sh(bt[0])); lg(cb != NULL); lg(fl);
}
void saveload_refresh(bool m) { call(110); lg(m); }
// The public constructors: the references (static initialisers run them too).
console_command::console_command(const char *name, const char *help, void (*func)())
{
    FO_CPP_CONSTRUCT(console_command, console_command_cs_cpp, this, name, help, func);
}
CmdLineParam::CmdLineParam(const char *name, const char *help, bool a) { FO_CPP_CONSTRUCT(CmdLineParam, CmdLineParam_cs_cpp, this, name, help, a); }
CmdLineParam::~CmdLineParam()
{
    FO_REF_SKIP(this, CmdLineParam);
    FO_CPP_DESTRUCT(CmdLineParam, CmdLineParam_cs_cpp, this);
}
savegame::savegame()
{
    FO_REF_SKIP(this, savegame);
    FO_CPP_CONSTRUCT(savegame, savegame_cs_cpp, this);
}
// The other public names of the ported functions (callers inside the units).
PUB(cmd_print_to_file) PUB(cmd_sysinfo) PUB(savegame_build_layout)
int saveload_save_to_slot() { return cpp_saveload_save_to_slot(); }
void saveload_delete_save(int b) { cpp_saveload_delete_save(b); }
int automap_labels_save() { return cpp_automap_labels_save(); }
void console_printf(const char *fmt, ...) { (void)fmt; call(111); }   // not called by the tested code

// The glue's console_printf (renamed by the tool): the jump to the Rust.
void glue_console_printf(const char *fmt, ...) __asm__("difftest_glue__Z14console_printfPKcz");

// Objects and buffers of the cases: logged as a small id, so both sides' frames compare.
static unsigned char obj_a[0x2000], obj_b[0x200];   // obj_a holds a whole savegame (0x1e18 bytes)
static CmdLineParam *cl_nodes[4];
static char ri_level[0x80], ri_script[0x20], ri_desc[0x100];
static int ri_unk, ri_version;
static float ri_time;
static uint64_t obj_id(const void *p)
{
    const unsigned char *b = (const unsigned char *)p;
    if (!p) return 0;
    if (b >= (unsigned char *)&savegame_state && b < (unsigned char *)&savegame_state + sizeof(savegame)) return 0x100000 + (b - (unsigned char *)&savegame_state);
    if (b >= savegame_buffer && b < savegame_buffer + SAVEGAME_BUFFER_SIZE) return 0x200000 + (b - savegame_buffer);
    if (b >= obj_a && b < obj_a + sizeof obj_a) return 0x300000 + (b - obj_a);
    if (p == ri_level) return 0x400001;
    if (p == ri_script) return 0x400002;
    if (p == ri_desc) return 0x400003;
    if (p == &ri_unk) return 0x400004;
    if (p == &ri_time) return 0x400005;
    if (p == &ri_version) return 0x400006;
    for (int i = 0; i < 4; i++)
        if (p == cl_nodes[i]) return 0x500000 + i;
    return 0x7;   // a local of the function (each side's own frame)
}
static const char *const fmts[] = { "plain text", "%d apples", "%s and %s", "%5.2f|%x|%c", "%%d %d %s", "", "%-8s|%3d|%g" };
static int pf_fmt, pf_i;
static double pf_d;
static const char *pf_s[3] = { "alpha", "Beta gamma", "" };
static int sg_extra_result;

struct extra_t {
    const char *name;
    void (*run)(bool rust);
};
static void x_console_command_ctor(bool rust)
{
    static const char *const names[] = { "zmax", "aaa_first", "zzz_last", "Pause_AI", "new_cmd", "m" };
    const char *name = names[ans_int(7, 6)];
    if (rust)
        rs_console_saves_console_command_ctor((console_command *)obj_a, name, "help", (void (*)())cmd_zmax);
    else
        FO_CPP_CONSTRUCT(console_command, console_command_cs_cpp, obj_a, name, "help", (void (*)())cmd_zmax);
}
static void x_cmdlineparam_ctor(bool rust)
{
    const char *name = ans_int(8, 4) ? "-foo" : NULL;
    bool a = ans_int(9, 2);
    if (rust)
        rs_console_saves_cmdlineparam_ctor((CmdLineParam *)obj_a, name, "help", a);
    else
        FO_CPP_CONSTRUCT(CmdLineParam, CmdLineParam_cs_cpp, obj_a, name, "help", a);
}
static void x_cmdlineparam_dtor(bool rust)
{
    CmdLineParam *p = cl_nodes[1];
    if (rust)
        rs_console_saves_cmdlineparam_dtor(p);
    else
        FO_CPP_DESTRUCT(CmdLineParam, CmdLineParam_cs_cpp, p);
}
static void x_savegame_ctor(bool rust)
{
    if (rust)
        rs_console_saves_savegame_ctor((savegame *)obj_a);
    else
        FO_CPP_CONSTRUCT(savegame, savegame_cs_cpp, obj_a);
}
static void x_print_to_file(bool rust) { (rust ? rs_console_saves_cmd_print_to_file : cpp_cmd_print_to_file)(); }
static void x_sysinfo(bool rust) { (rust ? rs_console_saves_cmd_sysinfo : cpp_cmd_sysinfo)(); }
static void x_printf(bool rust)
{
    const char *f = fmts[pf_fmt];
    switch (pf_fmt) {
    case 0: case 5: rust ? glue_console_printf(f) : cpp_console_printf(f); break;
    case 1: rust ? glue_console_printf(f, pf_i) : cpp_console_printf(f, pf_i); break;
    case 2: rust ? glue_console_printf(f, pf_s[0], pf_s[1]) : cpp_console_printf(f, pf_s[0], pf_s[1]); break;
    case 3: rust ? glue_console_printf(f, pf_d, pf_i, 'q') : cpp_console_printf(f, pf_d, pf_i, 'q'); break;
    case 4: rust ? glue_console_printf(f, pf_i, pf_s[2]) : cpp_console_printf(f, pf_i, pf_s[2]); break;
    default: rust ? glue_console_printf(f, pf_s[1], pf_i, pf_d) : cpp_console_printf(f, pf_s[1], pf_i, pf_d); break;
    }
}
static savegame *sg() { return &savegame_state; }
static void x_sg_write(bool rust)
{
    sg_extra_result = rust ? rs_console_saves_savegame_write(sg(), "summoner3.sav", 7, "My save")
                           : RG_CPP_REF(savegame_cs_cpp, sg())->write("summoner3.sav", 7, "My save");
}
static void x_sg_read(bool rust)
{
    sg_extra_result = rust ? rs_console_saves_savegame_read(sg(), "summoner3.sav", 1)
                           : RG_CPP_REF(savegame_cs_cpp, sg())->read("summoner3.sav", 1);
}
static void x_sg_read_info(bool rust)
{
    int *v = ans_int(10, 2) ? &ri_version : NULL;
    sg_extra_result = rust ? rs_console_saves_savegame_read_info(sg(), "x.sav", ri_level, ri_script, &ri_unk, &ri_time, ri_desc, v)
                           : RG_CPP_REF(savegame_cs_cpp, sg())->read_info("x.sav", ri_level, ri_script, &ri_unk, &ri_time, ri_desc, v);
}
static void x_sg_read_thumb(bool rust)
{
    sg_extra_result = rust ? rs_console_saves_savegame_read_thumbnail_file(sg(), "y.sav", 0)
                           : RG_CPP_REF(savegame_cs_cpp, sg())->read_thumbnail_file("y.sav", 0);
}
static void x_build_layout(bool rust) { (rust ? rs_console_saves_savegame_build_layout : cpp_savegame_build_layout)(); }
static void x_save_to_slot(bool rust) { sg_extra_result = (rust ? rs_console_saves_saveload_save_to_slot : cpp_saveload_save_to_slot)(); }
static void x_delete_save(bool rust)
{
    int b = ans_int(11, 3) - 1;
    (rust ? rs_console_saves_saveload_delete_save : cpp_saveload_delete_save)(b);
}
static void x_automap(bool rust) { sg_extra_result = (rust ? rs_console_saves_automap_labels_save : cpp_automap_labels_save)(); }
static const extra_t extras[] = {
    { "console_command::console_command", x_console_command_ctor }, { "CmdLineParam::CmdLineParam", x_cmdlineparam_ctor },
    { "CmdLineParam::~CmdLineParam", x_cmdlineparam_dtor }, { "savegame::savegame", x_savegame_ctor },
    { "cmd_print_to_file", x_print_to_file }, { "cmd_sysinfo", x_sysinfo }, { "console_printf", x_printf },
    { "savegame::write", x_sg_write }, { "savegame::read", x_sg_read }, { "savegame::read_info", x_sg_read_info },
    { "savegame::read_thumbnail_file", x_sg_read_thumb }, { "savegame_build_layout", x_build_layout },
    { "saveload_save_to_slot", x_save_to_slot }, { "saveload_delete_save", x_delete_save }, { "automap_labels_save", x_automap },
};
static const int N_EXTRAS = (int)(sizeof extras / sizeof extras[0]);

static void world_init_b()
{
    add(&savegame_state, sizeof(savegame));
    add(savegame_buffer, 0x10000);
    add(&savegame_file_version, 4); add(&level_time, 4); add(&savegame_thumbnail_bm, 4); add(&level_script_event_active, 1);
    add(saveload_entries, sizeof(saveload_entries)); add(&saveload_scroll_pos, 4); add(&saveload_selected_row, 4);
    add(saveload_name_input, sizeof saveload_name_input); add(&saveload_save_mode, 1);
    add(&cur_level_index, 4); add(&automap_corners_found, 4); add(&automap_num_labels, 4); add(automap_labels, sizeof(automap_labels));
    add(&level_info, sizeof(level_info));
    add(console_saves_cmdline_head(), sizeof(CmdLineParam)); add(console_saves_cmdline_initialized(), 1);
    add(obj_a, sizeof obj_a);
    for (int i = 0; i < 4; i++) {
        cl_nodes[i] = (CmdLineParam *)(obj_b + i * 0x40);
        add(cl_nodes[i], sizeof(CmdLineParam));
    }
    add(ri_level, sizeof ri_level); add(ri_script, sizeof ri_script); add(ri_desc, sizeof ri_desc);
    add(&ri_unk, 4); add(&ri_time, 4); add(&ri_version, 4); add(&sg_extra_result, 4);
    for (int i = 0; i < 1000; i++) {
        static char strs[1000][12];
        snprintf(strs[i], sizeof strs[i], "loc%d", i);
        localize_strings[i] = strs[i];
    }
}
static void random_world_b()
{
    memset(obj_a, 0xaa, sizeof obj_a);
    savegame_state.buffer = savegame_buffer;
    savegame_state.header.data = savegame_buffer;
    savegame_state.header.size = rndi(8) ? 0x1f8 : rndi(0x400);
    savegame_state.thumbnail.data = savegame_buffer + 0x200;
    savegame_state.thumbnail.size = rndi(8) ? 0xed1e : rndi(0x1000);
    savegame_state.used = savegame_state.header.size + savegame_state.thumbnail.size + rndi(0x40);
    savegame_file_version = rndi(100); level_time = rndf(); savegame_thumbnail_bm = rndi(100);
    level_script_event_active = rndi(2);
    for (int i = 0; i < 32; i++) {
        snprintf(saveload_entries[i].filename, 0x20, "summoner%d.sav", rndi(40));
        saveload_entries[i].level = rndi(4) ? rndi(51) : -1;
    }
    saveload_scroll_pos = rndi(8); saveload_selected_row = rndi(8);
    if (rndi(3) == 0) saveload_scroll_pos = saveload_selected_row = 0;
    snprintf(saveload_name_input, sizeof saveload_name_input, "Name %d", rndi(1000));
    saveload_save_mode = rndi(2);
    cur_level_index = rndi(6) == 0 ? -1 : rndi(51); automap_corners_found = rndi(5) != 0;
    automap_num_labels = rndi(33);
    for (int i = 0; i < 32; i++) {
        automap_labels[i].type = rndi(2); automap_labels[i].x = rndf(); automap_labels[i].z = rndf();
        automap_labels[i].layer = rndi(4); snprintf(automap_labels[i].text, 0x20, "label %d", rndi(100));
    }
    snprintf(level_script_name, 0x20, "%s", rndi(2) ? "default" : "intro");
    // The command-line list: the head and four nodes (arg NULL: free_arg is a stand-in).
    CmdLineParam *h = console_saves_cmdline_head();
    *console_saves_cmdline_initialized() = rndi(4) != 0;
    CmdLineParam *prev = h;
    for (int i = 0; i < 4; i++) {
        CmdLineParam *n = cl_nodes[i];
        memset(n, 0, sizeof *n);
        n->name = rndi(5) ? "-x" : NULL;
        n->prev = prev;
        prev->next = n;
        prev = n;
    }
    prev->next = h;
    h->prev = prev;
    pf_fmt = rndi(7); pf_i = rndi(2000) - 1000; pf_d = rndf();
    memset(ri_level, 0x55, sizeof ri_level); memset(ri_script, 0x55, sizeof ri_script); memset(ri_desc, 0x55, sizeof ri_desc);
    ri_unk = rndi(9); ri_time = rndf(); ri_version = rndi(9); sg_extra_result = 0;
    // A full command table now and then (the constructor's first test).
    if (rndi(10) == 0)
        current_command_count = 300;
}

static const int T_X0 = T_CMD0 + N_CMDS;
static const int F_COUNT = T_X0 + N_EXTRAS;
static const char *fname(int f)
{
    return f == T_PROCESS_COMMAND ? "process_command" : f == T_EXECUTE_COMMAND_LINE ? "execute_command_line"
         : f < T_X0 ? cmds[f - T_CMD0].name : extras[f - T_X0].name;
}

// ---- One side -------------------------------------------------------------------------------------------------------------
struct side_t {
    long long result;
    int jumped;
    char file[4096];
    int file_len;
};
static char exec_line[300];
static int pc_types;
static void read_file(side_t *s)
{
    char path[600];
    snprintf(path, sizeof path, "%s\\levelchars.txt", outdir);
    FILE *fp = fopen(path, "rb");
    s->file_len = fp ? (int)fread(s->file, 1, sizeof s->file, fp) : -1;
    if (fp)
        fclose(fp);
    // A scanner may hold the new file for a moment: retry until it is gone (a file left over would be appended to).
    for (int tries = 0; remove(path) != 0 && tries < 200; tries++) {
        FILE *t = fopen(path, "rb");
        if (!t)
            break;
        fclose(t);
        Sleep(5);
    }
}
static void run(int f, bool rust, side_t *s)
{
    s->result = 0;
    s->jumped = 0;
    if (f == T_EXECUTE_COMMAND_LINE) {
        s->result = rust ? difftest_glue_execute_command_line(exec_line) : cpp_execute_command_line(exec_line);
    } else {
        // The caller's setjmp (execute_command_line's in the game).
        if (setjmp(*cv.error_jmp) == 0) {
            if (f == T_PROCESS_COMMAND) {
                if (rust)
                    rs_console_saves_process_command(pc_types);
                else
                    cpp_process_command(pc_types);
            } else if (f < T_X0) {
                const fn_t &c = cmds[f - T_CMD0];
                (rust ? c.rs : c.cpp)();
            } else {
                extras[f - T_X0].run(rust);
            }
        } else {
            s->jumped = 1;
        }
    }
    if (f == T_EXECUTE_COMMAND_LINE || (f >= T_CMD0 && cmds[f - T_CMD0].cpp == cpp_cmd_levelchars))
        read_file(s);   // only levelchars writes a file, also when a command line runs it (a file test per case was slow)
    else
        s->file_len = -1;
}

int main(int argc, char **argv)
{
    long cases = argc > 1 ? atol(argv[1]) : 100000;
    uint64_t seed = argc > 2 ? strtoull(argv[2], NULL, 10) : 1;
    snprintf(outdir, sizeof outdir, "%s", argc > 3 ? argv[3] : ".");
    bool trace = argc > 4;   // a 4th argument: the case numbers on stderr (to find a hang)
    {
        side_t junk;
        read_file(&junk);   // a levelchars.txt left by an earlier run
    }
    cpp_init_char_types(0);   // console.cpp with RUST_ENGINE_MISC: the public name is engine_misc's glue (a stub here)
    for (int i = 0; i < 8; i++) {
        chars[i] = (Character *)calloc(1, sizeof(Character));
        chars[i]->info = &infos[i];
    }
    world_init();
    world_init_b();
    // The command table as the static initialisers left it: written back before every case (a case may insert a
    // command or set the count to 300).
    static console_command *cmds0[MAX_CONSOLE_COMMANDS];
    memcpy(cmds0, Console_commands, sizeof cmds0);
    int count0 = current_command_count;
    unsigned char *w0 = (unsigned char *)malloc(world_bytes), *wc = (unsigned char *)malloc(world_bytes),
                  *wr = (unsigned char *)malloc(world_bytes);
    static log_t log_c, log_r;
    static side_t sc, sr;
    long calls[96] = { 0 }, diffs[96] = { 0 };
    long total = 0;
    rng = seed * 0x2545f4914f6cdd1dull + 1;
    static const int type_sets[] = { -1, 1, 2, 8, 0x10, 0xc1, 0xc0, 0x40, 0x80, 0x18, 0x0a, 0x3, 0x100, 0x600, 0 };
    for (long c = 0; c < cases; c++) {
        int f = (int)(c % F_COUNT);
        if (trace) {
            fprintf(stderr, "case %ld %s\n", c, fname(f));
            fflush(stderr);
        }
        memcpy(Console_commands, cmds0, sizeof cmds0);
        current_command_count = count0;
        random_world(f);
        if (f >= T_X0)
            random_world_b();
        if (f == T_EXECUTE_COMMAND_LINE) {
            random_line(exec_line, 290, rndi(8) != 0);
            if (rndi(30) == 0)
                exec_line[0] = 0;
        }
        pc_types = rndi(3) ? type_sets[rndi((int)(sizeof type_sets / sizeof type_sets[0]))] : (int)(rnd() & 0x7ff);
        world_get(w0);
        case_seed = rnd();

        cur_log = &log_c; log_c.n = 0; call_no = 0;
        run(f, false, &sc);
        world_get(wc);

        world_set(w0);
        cur_log = &log_r; log_r.n = 0; call_no = 0;
        run(f, true, &sr);
        world_get(wr);

        if (f == T_EXECUTE_COMMAND_LINE) {
            // command_line_cursor and rest_of_command_line point into each side's own 256-byte line copy, a local of
            // the function (the C++'s) or of the glue (the Rust's): two frames, two addresses. Not compared.
            size_t o = 0;
            for (int i = 0; i < n_world; o += world[i].n, i++)
                if (world[i].p == (void *)cv.command_line_cursor || world[i].p == (void *)&rest_of_command_line) {
                    memset(wc + o, 0, world[i].n);
                    memset(wr + o, 0, world[i].n);
                }
        }
        calls[f]++;
        bool d = sc.result != sr.result || sc.jumped != sr.jumped || log_c.n != log_r.n ||
                 memcmp(log_c.v, log_r.v, log_c.n * sizeof(uint64_t)) != 0 || memcmp(wc, wr, world_bytes) != 0 ||
                 sc.file_len != sr.file_len || (sc.file_len > 0 && memcmp(sc.file, sr.file, sc.file_len) != 0);
        if (d) {
            diffs[f]++;
            total++;
            if (total <= 10) {
                printf("case %ld %s: result %lld/%lld jumped %d/%d log %d/%d file %d/%d", c, fname(f), sc.result, sr.result,
                       sc.jumped, sr.jumped, log_c.n, log_r.n, sc.file_len, sr.file_len);
                for (size_t i = 0, o = 0; i < (size_t)n_world; o += world[i].n, i++)
                    if (memcmp(wc + o, wr + o, world[i].n)) {
                        printf(" world range %d differs", (int)i);
                        break;
                    }
                printf("\n");
                if (total <= 2 && (sc.file_len > 0 || sr.file_len > 0))
                    printf("--- C++ file:\n%.*s\n--- Rust file:\n%.*s\n---\n", sc.file_len > 0 ? sc.file_len : 0, sc.file,
                           sr.file_len > 0 ? sr.file_len : 0, sr.file);
            }
        }
    }
    for (int f = 0; f < F_COUNT; f++)
        printf("  %-28s %8ld calls %6ld differences\n", fname(f), calls[f], diffs[f]);
    printf("console_saves difftest total: %ld cases, %ld differences\n", cases, total);
    return total ? 1 : 0;
}
