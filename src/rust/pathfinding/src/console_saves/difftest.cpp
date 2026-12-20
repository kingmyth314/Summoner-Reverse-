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
static const int F_COUNT = T_CMD0 + N_CMDS;
static const char *fname(int f)
{
    return f == T_PROCESS_COMMAND ? "process_command" : f == T_EXECUTE_COMMAND_LINE ? "execute_command_line" : cmds[f - T_CMD0].name;
}

// ---- The world ----------------------------------------------------------------------------------------------------------
static console_saves_console_vars cv;
struct range {
    void *p;
    size_t n;
};
static range world[64];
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
            } else {
                const fn_t &c = cmds[f - T_CMD0];
                (rust ? c.rs : c.cpp)();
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
    unsigned char *w0 = (unsigned char *)malloc(world_bytes), *wc = (unsigned char *)malloc(world_bytes),
                  *wr = (unsigned char *)malloc(world_bytes);
    static log_t log_c, log_r;
    static side_t sc, sr;
    long calls[64] = { 0 }, diffs[64] = { 0 };
    long total = 0;
    rng = seed * 0x2545f4914f6cdd1dull + 1;
    static const int type_sets[] = { -1, 1, 2, 8, 0x10, 0xc1, 0xc0, 0x40, 0x80, 0x18, 0x0a, 0x3, 0x100, 0x600, 0 };
    for (long c = 0; c < cases; c++) {
        int f = (int)(c % F_COUNT);
        if (trace) {
            fprintf(stderr, "case %ld %s\n", c, fname(f));
            fflush(stderr);
        }
        random_world(f);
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
