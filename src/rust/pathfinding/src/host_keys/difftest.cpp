// The driver of tools/rust-host_keys-difftest.mjs (round 14 stage 2, 2026-12-22; src/rust/notes/keys_host.md): the keys host's
// C++ reference (modern/keys.cpp and experimental/controller.cpp, #included here, so their static functions can be called)
// against its Rust (src/rust/pathfinding/src/host_keys.rs, compiled alone with --cfg host_keys_difftest), out of the game.
//
// One scenario per run, from a seed: a fake summonerfix.ini ([KeyBindings], [ConsoleKeys], [Game], [Debug], [Controller], with
// odd entries: hex codes, long names, comments, mouse buttons, Mouse4/5, out-of-range numbers), a fake clock, a fake XInput
// (which of the three DLLs exist, a state table per frame: slot, sticks, triggers, buttons) and fake game globals. Each side
// runs the same steps: init, window messages through its message handler, the bind / physical / mouse / raw-key entry points,
// reloads after the ini changed, the agent speed key, then the controller's init and 300 frames with synthetic states. Every
// call out (key_mark with the bind it sees, mouse_mark_button, mouse_set_pos, execute_command_line, the log lines, exp_log,
// HostTrace, CreateThread) and a state dump after each reload go into the side's event list; the two lists must be equal.
// Then the pure parsers: KeyParse (keynames.h) and pad_key_parse (controller.cpp) against the Rust on random strings, KeyNameOf
// on every code, KeyParseSection on random sections (the Bindings bytes and the count).
//
//   host_keys-difftest.exe SEED [MUTANT] [FAULT] [-v]   exit 0 equal, 1 different (the first difference printed), 2 usage
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <string>
#include <vector>

// ---- the stand-ins both sides call (the C++ through these #defines, the Rust through its link names) ------------------
extern "C" {
DWORD WINAPI dt_GetTickCount();
BOOL WINAPI dt_QueryPerformanceCounter(LARGE_INTEGER *c);
BOOL WINAPI dt_QueryPerformanceFrequency(LARGE_INTEGER *f);
HMODULE WINAPI dt_LoadLibraryA(LPCSTR name);
FARPROC WINAPI dt_GetProcAddress(HMODULE m, LPCSTR name);
BOOL WINAPI dt_FreeLibrary(HMODULE m);
DWORD WINAPI dt_GetPrivateProfileSectionA(LPCSTR app, LPSTR out, DWORD size, LPCSTR file);
HANDLE WINAPI dt_CreateThread(LPSECURITY_ATTRIBUTES sa, SIZE_T stack, LPTHREAD_START_ROUTINE start, LPVOID arg, DWORD flags, LPDWORD tid);
}
#define GetTickCount dt_GetTickCount
#define QueryPerformanceCounter dt_QueryPerformanceCounter
#define QueryPerformanceFrequency dt_QueryPerformanceFrequency
#define LoadLibraryA dt_LoadLibraryA
#define GetProcAddress dt_GetProcAddress
#define FreeLibrary dt_FreeLibrary
#define GetPrivateProfileSectionA dt_GetPrivateProfileSectionA
#define CreateThread dt_CreateThread

#include "../../../../decomp/modern/keys.cpp"
#include "../../../../decomp/experimental/controller.cpp"

#undef GetTickCount
#undef QueryPerformanceCounter
#undef QueryPerformanceFrequency
#undef LoadLibraryA
#undef GetProcAddress
#undef FreeLibrary
#undef GetPrivateProfileSectionA
#undef CreateThread

// ---- the Rust ----------------------------------------------------------------------------------------------------------
extern "C" {
void rs_host_keys_test_reset(int fault, int mutant);
void rs_host_keys_test_reload();
int rs_host_keys_test_key_parse(const char *s);
void rs_host_keys_test_key_name(int code, char *out);
int rs_host_keys_test_parse_section(const char *section, Bindings *out);
void rs_host_keys_test_state(Bindings *b, unsigned char *cmds, int *out);
void rs_host_keys_init();
int rs_host_keys_bind(int code);
int rs_host_keys_physical(int code);
void rs_host_keys_mark_raw(int code, int down);
void rs_host_keys_mouse_button(int button, int down);
void rs_host_keys_agent_speed(int on);
float rs_host_keys_speed_active();
int rs_host_keys_speed_badge();
void rs_host_keys_controller_init();
void rs_host_keys_controller_frame();
void rs_host_keys_set_synthetic(int lx, int ly, int rx, int ry, unsigned buttons, unsigned long ms);
int rs_host_keys_synthetic_done();
}

// ---- the world -----------------------------------------------------------------------------------------------------------
static int side;                         // 0 the C++, 1 the Rust
static std::vector<std::string> ev[2];   // each side's events
static bool verbose;

static void evf(const char *fmt, ...)
{
    char b[2048];
    va_list ap;
    va_start(ap, fmt);
    _vsnprintf(b, sizeof b - 1, fmt, ap);
    va_end(ap);
    b[sizeof b - 1] = 0;
    ev[side].push_back(b);
}

static unsigned long long rng;
static unsigned rnd()
{
    rng ^= rng << 13;
    rng ^= rng >> 7;
    rng ^= rng << 17;
    return (unsigned)(rng >> 16);
}
static unsigned pick(unsigned n) { return rnd() % n; }

struct IniLine { std::string sec, text; };
static std::vector<IniLine> ini;
static DWORD tick;
static long long qpc, qpf;
static unsigned dll_mask, xinput_proc_mask;   // which DLLs load, which export XInputGetState
static int pad_connected = -1;               // the slot that answers, or -1
static PadGamepad pad_now;
static bool foreground = true, trace_on, host_on = true;
static os_msg_handler handler[2];

int gameseq_state_cur, game_flags, key_layout, mouse_screen_w, mouse_screen_h, game_mouse_x, game_mouse_y, mouse_x, mouse_y;
bool mouse_inited;
float frametime_divisor = 1.0f;

static const char *names[] = { "Esc", "escape", "ESCAPE", "1", "0", "Minus", "Tab", "q", "W", "e", "S", "s", "Down", "down", "Up",
    "Left", "Right", "Space", "Enter", "LShift", "RShift", "LCtrl", "RCtrl", "LAlt", "RAlt", "CapsLock", "F1", "f10", "F11", "F12",
    "NumpadEnter", "NumpadSlash", "Numpad5", "Home", "End", "Delete", "Insert", "PageUp", "Grave", "Backslash", "X", "I", "H", "M",
    "C", "MouseLeft", "mouseright", "MouseMiddle", "Mouse4", "Mouse5", "0x1e", "0X1F", "0x9c", "0xff", "0x100", "0x0", "0x",
    "0xg", "0x7fffffffff", "0x00000001e", "Foo", "", " ", "\t E", "E ;c", "E\tx", "LBracket", "Apostrophe", "Semicolon",
    "abcdefghijklmnopqrstuvwxyz01234", "abcdefghijklmnopqrstuvwxyz012345", "abcdefghijklmnopqrstuvwxyz0123456", "none", "None",
    "NumpadStar", "ScrollLock", "NumLock", "F5", "Numpad0", "NumpadPeriod", "Comma", "Period", "Slash", "Equals" };
#define NNAMES (int)(sizeof names / sizeof names[0])

static std::string rname() { return names[pick(NNAMES)]; }

static void gen_section(const char *sec)
{
    for (size_t i = 0; i < ini.size();)
        if (ini[i].sec == sec) ini.erase(ini.begin() + i); else i++;
    int n = pick(12);
    for (int i = 0; i < n; i++) {
        std::string l;
        switch (pick(12)) {
        case 0: l = "; " + rname() + "=" + rname(); break;
        case 1: l = "#" + rname() + "=" + rname(); break;
        case 2: l = rname(); break;
        case 3: l = rname() + " = " + rname(); break;
        default: l = rname() + "=" + rname(); break;
        }
        if (!strcmp(sec, "ConsoleKeys") && pick(3)) {
            static const char *cmds[] = { "party_controller_check", "gamma 1.2", "", "camera_mode 1", "god", "x" };
            l = rname() + "=" + cmds[pick(6)];
            if (pick(5) == 0) l += std::string(pick(120), 'a' + pick(26));
        }
        ini.push_back({ sec, l });
    }
}

static void set_key(const char *sec, const char *key, const std::string &v)
{
    std::string k = key;
    for (size_t i = 0; i < ini.size(); i++)
        if (ini[i].sec == sec && !_strnicmp(ini[i].text.c_str(), key, k.size()) && ini[i].text[k.size()] == '=') {
            ini[i].text = k + "=" + v;
            return;
        }
    ini.push_back({ sec, k + "=" + v });
}

static void gen_game_keys()
{
    static const char *f[] = { "3", "2.5", "0.5", "9", "abc", "8", "1", "4.25", "" };
    static const char *m[] = { "Toggle", "Hold", "hold", "x", "" };
    if (pick(2)) set_key("Game", "ConfigKey", pick(4) ? rname() : "none");
    if (pick(2)) set_key("Game", "SpeedKey", rname());
    if (pick(2)) set_key("Game", "SpeedFactor", f[pick(9)]);
    if (pick(2)) set_key("Game", "SpeedMode", m[pick(5)]);
    if (pick(2)) set_key("Game", "SpeedBadge", pick(2) ? "0" : "1");
    if (pick(2)) set_key("Debug", "ScriptEditorKey", pick(3) ? rname() : "none");
}

static void gen_controller()
{
    static const char *keys[] = { "A", "B", "X", "Y", "LB", "RB", "LT", "RT", "Start", "Back", "DPadUp", "DPadRight", "DPadDown",
        "DPadLeft", "LS", "RS", "CameraLeft", "CameraRight", "CameraUp", "CameraDown" };
    char b[32];
    set_key("Controller", "Enabled", pick(3) ? "1" : "0");
    if (pick(2)) { sprintf(b, "%d", (int)pick(40000) - 2000); set_key("Controller", "DeadZone", b); }
    if (pick(2)) { sprintf(b, "%d", (int)pick(6000)); set_key("Controller", "CursorSpeed", b); }
    if (pick(2)) { sprintf(b, "%d", (int)pick(34000)); set_key("Controller", "CameraThreshold", b); }
    if (pick(2)) { sprintf(b, "%d", (int)pick(300)); set_key("Controller", "TriggerThreshold", b); }
    for (int i = 0; i < 20; i++)
        if (pick(4) == 0) set_key("Controller", keys[i], pick(5) ? rname() : "none");
}

static const char *ini_find(const char *sec, const char *key)
{
    size_t k = strlen(key);
    for (size_t i = 0; i < ini.size(); i++)
        if (!_stricmp(ini[i].sec.c_str(), sec) && !_strnicmp(ini[i].text.c_str(), key, k) && ini[i].text[k] == '=')
            return ini[i].text.c_str() + k + 1;
    return NULL;
}

static void world_reset(unsigned long long seed)
{
    rng = seed * 0x9E3779B97F4A7C15ull + 1;
    for (int i = 0; i < 4; i++) rnd();
    ini.clear();
    gen_section("KeyBindings");
    gen_section("ConsoleKeys");
    gen_game_keys();
    gen_controller();
    tick = 1000000 + pick(100000);
    qpc = pick(1000000);
    qpf = pick(2) ? 10000000 : 3579545;
    dll_mask = pick(8);
    xinput_proc_mask = pick(8);
    pad_connected = pick(3) ? (int)pick(4) : -1;
    memset(&pad_now, 0, sizeof pad_now);
    foreground = true;
    trace_on = pick(2) != 0;
    host_on = pick(10) != 0;
    gameseq_state_cur = pick(2) ? 4 : (int)pick(3);
    game_flags = 0;
    key_layout = pick(5);
    static const int ws[] = { 800, 1024, 1280, 1920, 0 };
    mouse_screen_w = ws[pick(5)];
    mouse_screen_h = mouse_screen_w * 3 / 4;
    mouse_inited = pick(8) != 0;
    game_mouse_x = mouse_screen_w ? (int)pick(mouse_screen_w) : 0;
    game_mouse_y = mouse_screen_h ? (int)pick(mouse_screen_h) : 0;
    mouse_x = game_mouse_x;
    mouse_y = game_mouse_y;
    frametime_divisor = 1.0f;
}

extern "C" {
DWORD WINAPI dt_GetTickCount() { return tick; }
BOOL WINAPI dt_QueryPerformanceCounter(LARGE_INTEGER *c) { c->QuadPart = qpc; return TRUE; }
BOOL WINAPI dt_QueryPerformanceFrequency(LARGE_INTEGER *f) { f->QuadPart = qpf; return TRUE; }
static const char *dlls[] = { "xinput1_4.dll", "xinput1_3.dll", "xinput9_1_0.dll" };
HMODULE WINAPI dt_LoadLibraryA(LPCSTR name)
{
    for (int i = 0; i < 3; i++)
        if (!strcmp(name, dlls[i])) { evf("LoadLibrary %s -> %d", name, (dll_mask >> i) & 1); return (dll_mask >> i) & 1 ? (HMODULE)(INT_PTR)(0x1000 + i) : NULL; }
    evf("LoadLibrary %s (other)", name);
    return NULL;
}
static DWORD WINAPI fake_xinput(DWORD slot, PadState *s)
{
    if ((int)slot != pad_connected)
        return ERROR_DEVICE_NOT_CONNECTED;
    s->dwPacketNumber = tick;
    s->Gamepad = pad_now;
    return ERROR_SUCCESS;
}
FARPROC WINAPI dt_GetProcAddress(HMODULE m, LPCSTR name)
{
    int i = (int)(INT_PTR)m - 0x1000;
    bool has = i >= 0 && i < 3 && ((xinput_proc_mask >> i) & 1) && !strcmp(name, "XInputGetState");
    evf("GetProcAddress %d %s -> %d", i, name, has);
    return has ? (FARPROC)(void *)fake_xinput : NULL;
}
BOOL WINAPI dt_FreeLibrary(HMODULE m) { evf("FreeLibrary %d", (int)(INT_PTR)m - 0x1000); return TRUE; }
DWORD WINAPI dt_GetPrivateProfileSectionA(LPCSTR app, LPSTR out, DWORD size, LPCSTR file)
{
    std::string all;
    for (size_t i = 0; i < ini.size(); i++)
        if (!_stricmp(ini[i].sec.c_str(), app)) { all += ini[i].text; all.push_back(0); }
    DWORD n = (DWORD)all.size();
    if (n + 1 > size) n = size - 2;   // too small: cut, double NUL, size - 2 (the API's answer)
    memcpy(out, all.data(), n);
    out[n] = 0;
    if (n + 1 < size) out[n + 1] = 0;
    return n;
}
HANDLE WINAPI dt_CreateThread(LPSECURITY_ATTRIBUTES, SIZE_T, LPTHREAD_START_ROUTINE, LPVOID, DWORD, LPDWORD)
{
    evf("CreateThread");
    return NULL;
}
}

// The host's services and the game's input (the C++ reference's link names).
void modern_log(const char *fmt, ...)
{
    char b[1024];
    va_list ap;
    va_start(ap, fmt);
    _vsnprintf(b, sizeof b - 3, fmt, ap);
    va_end(ap);
    b[sizeof b - 3] = 0;
    evf("log %s", b);
}
bool modern_host() { return host_on; }
const char *modern_ini_path() { return "C:\\fake\\summonerfix.ini"; }
const char *modern_dir() { return "C:\\fake"; }
int modern_ini_int(const char *section, const char *key, int def)
{
    const char *v = ini_find(section, key);
    return v ? atoi(v) : def;
}
void modern_ini_str(const char *section, const char *key, const char *def, char *out, int size)
{
    const char *v = ini_find(section, key);
    lstrcpynA(out, v ? v : def, size);
}
bool modern_host_trace_on() { return trace_on; }
void modern_host_trace(const char *fmt, ...)
{
    char b[1024];
    va_list ap;
    va_start(ap, fmt);
    _vsnprintf(b, sizeof b - 1, fmt, ap);
    va_end(ap);
    b[sizeof b - 1] = 0;
    evf("trace %s", b);
}
int exp_ini_int(const char *section, const char *key, int def) { return modern_ini_int(section, key, def); }
int exp_ini_string(const char *section, const char *key, const char *def, char *out, int n)
{
    modern_ini_str(section, key, def, out, n);
    return (int)strlen(out);
}
void exp_log(const char *fmt, ...)
{
    char b[1024];
    va_list ap;
    va_start(ap, fmt);
    _vsnprintf(b, sizeof b - 1, fmt, ap);
    va_end(ap);
    b[sizeof b - 1] = 0;
    evf("exp %s", b);
}
void exp_cheats_load_keys() { evf("cheats load"); }
void exp_cheat_key(int scan) { evf("cheat key %d", scan); }
void key_mark(int code, int down, int latency)
{
    int bound = side ? rs_host_keys_bind(code) : modern_key_bind(code);   // the game's key_mark asks the binding first
    evf("key_mark %d %d %d -> %d", code, down, latency, bound);
}
void mouse_mark_button(int button, bool down) { evf("mouse %d %d", button, down ? 1 : 0); }
void mouse_set_pos(int x, int y) { evf("setpos %d %d", x, y); }
HWND os_get_main_wnd() { return NULL; }
bool os_foreground() { return foreground; }
void os_add_msg_handler(os_msg_handler h) { evf("add handler"); handler[side] = h; }
int execute_command_line(const char *line) { evf("command \"%s\"", line); return 0; }

extern "C" {
int host_keys_c_fmt(char *buf, size_t cap, const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    int n = _vsnprintf(buf, cap, fmt, ap);
    va_end(ap);
    return n;
}
void host_keys_c_log(const char *s) { modern_log("%s", s); }
void host_keys_c_exp_log(const char *s) { exp_log("%s", s); }
int host_keys_c_exp_ini_int(const char *sec, const char *key, int def) { return exp_ini_int(sec, key, def); }
int host_keys_c_exp_ini_string(const char *sec, const char *key, const char *def, char *out, int n) { return exp_ini_string(sec, key, def, out, n); }
void host_keys_c_cheats_load_keys() { exp_cheats_load_keys(); }
void host_keys_c_cheat_key(int scan) { exp_cheat_key(scan); }
int host_keys_c_host() { return modern_host() ? 1 : 0; }
const char *host_keys_c_ini_path() { return modern_ini_path(); }
const char *host_keys_c_dir() { return modern_dir(); }
int host_keys_c_ini_int(const char *sec, const char *key, int def) { return modern_ini_int(sec, key, def); }
void host_keys_c_ini_str(const char *sec, const char *key, const char *def, char *out, int size) { modern_ini_str(sec, key, def, out, size); }
int host_keys_c_trace_on() { return modern_host_trace_on() ? 1 : 0; }
void host_keys_c_trace(const char *s) { modern_host_trace("%s", s); }
void host_keys_c_key_mark(int code, int down, int latency) { key_mark(code, down, latency); }
void host_keys_c_mouse_mark_button(int button, int down) { mouse_mark_button(button, down != 0); }
void host_keys_c_mouse_set_pos(int x, int y) { mouse_set_pos(x, y); }
HWND host_keys_c_main_wnd() { return os_get_main_wnd(); }
int host_keys_c_foreground() { return os_foreground() ? 1 : 0; }
void host_keys_c_add_msg_handler(void (*h)(UINT, WPARAM, LPARAM)) { os_add_msg_handler(h); }
int host_keys_c_execute_command_line(const char *line) { return execute_command_line(line); }
struct host_keys_globals {
    int *gameseq_state_cur, *game_flags;
    float *frametime_divisor;
    int *key_layout, *mouse_screen_w, *mouse_screen_h;
    bool *mouse_inited;
    int *game_mouse_x, *game_mouse_y, *mouse_x, *mouse_y;
};
const host_keys_globals *host_keys_c_globals()
{
    static const host_keys_globals g = { &gameseq_state_cur, &game_flags, &frametime_divisor, &key_layout, &mouse_screen_w,
                                         &mouse_screen_h, &mouse_inited, &game_mouse_x, &game_mouse_y, &mouse_x, &mouse_y };
    return &g;
}
}

// ---- the two sides ---------------------------------------------------------------------------------------------------------
static unsigned long long fnv(const void *p, size_t n, unsigned long long h = 1469598103934665603ull)
{
    for (size_t i = 0; i < n; i++) { h ^= ((const unsigned char *)p)[i]; h *= 1099511628211ull; }
    return h;
}

static void state_dump()
{
    Bindings b;
    static unsigned char cmds[256 * 96];
    int s[7];
    if (side == 0) {
        b = *key_bind;
        memcpy(cmds, ck->cmd, sizeof cmds);
        float f = speed_factor;
        s[0] = (int)config_vk; s[1] = (int)speed_vk; s[2] = speed_toggle; memcpy(&s[3], &f, 4); s[4] = editor_scan; s[5] = speed_badge; s[6] = keys_on;
    } else {
        rs_host_keys_test_state(&b, cmds, s);
    }
    evf("state bind %016llx cmds %016llx cfg %d speed %d toggle %d factor %08x editor %d badge %d on %d", fnv(&b, sizeof b),
        fnv(cmds, sizeof cmds), s[0], s[1], s[2], s[3], s[4], s[5], s[6]);
}

static void run_side(int sd, unsigned long long seed)
{
    side = sd;
    world_reset(seed);
    // init
    if (sd == 0) modern_keys_init(); else rs_host_keys_init();
    state_dump();
    for (int step = 0; step < 300; step++) {
        switch (pick(11)) {
        case 0: case 1: case 2: {
            static const UINT msgs[] = { WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_XBUTTONDOWN, WM_XBUTTONUP, WM_MOUSEMOVE };
            UINT msg = msgs[pick(7)];
            int how = pick(3), scan = how == 0 ? (int)pick(256) : (int)rs_host_keys_test_key_parse(rname().c_str()) & 0xff;
            if (how == 2) {   // a key the ini binds (or gives a console command): the lines' left sides
                std::vector<std::string> lhs;
                for (size_t i = 0; i < ini.size(); i++)
                    if (ini[i].sec == "KeyBindings" || ini[i].sec == "ConsoleKeys") lhs.push_back(ini[i].text.substr(0, ini[i].text.find('=')));
                if (!lhs.empty()) scan = rs_host_keys_test_key_parse(lhs[pick((unsigned)lhs.size())].c_str()) & 0xff;
            }
            LPARAM lp = ((LPARAM)(scan & 0x7f) << 16) | ((scan & 0x80) ? 0x01000000 : 0) | (pick(4) == 0 ? 0x40000000 : 0) | 1;
            WPARAM wp = (WPARAM)pick(4) << 16;
            evf("msg %x %llx %llx", msg, (unsigned long long)wp, (unsigned long long)lp);
            if (handler[sd]) handler[sd](msg, wp, lp);
            break;
        }
        case 3: {
            int code = (int)pick(262) - 3, p = (int)pick(300), own = pick(2);
            int r1 = sd ? rs_host_keys_bind(code) : modern_key_bind(code);
            if (own) p = r1 & 0xff;   // the game key just produced: which physical key gave it (key_to_ascii's question)
            int r2 = sd ? rs_host_keys_physical(p) : modern_key_physical(p);
            evf("bind %d -> %d; physical %d -> %d", code, r1, p, r2);
            break;
        }
        case 4: {
            int b = pick(5), d = pick(2);
            evf("mouse_button %d %d", b, d);
            if (sd) rs_host_keys_mouse_button(b, d); else modern_mouse_button(b, d != 0);
            break;
        }
        case 5: {
            int c = pick(256), d = pick(2);
            evf("mark_raw %d %d", c, d);
            if (sd) rs_host_keys_mark_raw(c, d); else modern_key_mark_raw(c, d);
            break;
        }
        case 6: {
            switch (pick(4)) {
            case 0: gen_section("KeyBindings"); break;
            case 1: gen_section("ConsoleKeys"); break;
            case 2: gen_game_keys(); break;
            default: break;   // nothing changed
            }
            evf("reload");
            if (sd) rs_host_keys_test_reload();
            else { load_bindings(false); load_game_keys(); load_console_keys(); exp_cheats_load_keys(); }
            state_dump();
            break;
        }
        case 7:
            gameseq_state_cur = pick(2) ? 4 : (int)pick(3);
            evf("state %d", gameseq_state_cur);
            break;
        case 8: {
            int on = pick(2);
            if (sd) rs_host_keys_agent_speed(on); else modern_keys_agent_speed(on != 0);
            float a = sd ? rs_host_keys_speed_active() : modern_keys_speed_active();
            int bd = sd ? rs_host_keys_speed_badge() : modern_keys_speed_badge();
            unsigned u; memcpy(&u, &a, 4);
            evf("speed %d: active %08x badge %d", on, u, bd);
            break;
        }
        default:
            state_dump();
            break;
        }
    }
    // the controller
    evf("controller init");
    if (sd) rs_host_keys_controller_init(); else exp_controller_init();
    for (int f = 0; f < 300; f++) {
        if (pick(25) == 0) {
            int lx = (int)pick(80000) - 40000, ly = (int)pick(80000) - 40000, rx = (int)pick(80000) - 40000, ry = (int)pick(80000) - 40000;
            unsigned buttons = rnd() & (pick(2) ? 0x3F3FF : 0xFFFFF);
            unsigned long ms = pick(200);
            evf("synthetic %d %d %d %d %x %lu", lx, ly, rx, ry, buttons, ms);
            if (sd) rs_host_keys_set_synthetic(lx, ly, rx, ry, buttons, ms); else ExpControllerSetSynthetic(lx, ly, rx, ry, buttons, ms);
        }
        if (pick(5) == 0) {
            static const short sv[] = { 0, 1, -1, 7849, 7850, -7850, 11999, 12000, 12001, 15999, 16000, 16001, -16001, 32767, -32768, 24000, -24000 };
            pad_now.wButtons = (WORD)(pick(3) ? (rnd() & 0xF3FF) : (rnd() & 0xffff));
            pad_now.bLeftTrigger = (BYTE)(pick(2) ? pick(256) : 25 + pick(10));
            pad_now.bRightTrigger = (BYTE)(pick(2) ? pick(256) : 25 + pick(10));
            pad_now.sThumbLX = pick(2) ? sv[pick(17)] : (SHORT)(rnd() & 0xffff);
            pad_now.sThumbLY = pick(2) ? sv[pick(17)] : (SHORT)(rnd() & 0xffff);
            pad_now.sThumbRX = pick(2) ? sv[pick(17)] : (SHORT)(rnd() & 0xffff);
            pad_now.sThumbRY = pick(2) ? sv[pick(17)] : (SHORT)(rnd() & 0xffff);
        }
        if (pick(60) == 0) pad_connected = pick(3) ? (int)pick(4) : -1;
        foreground = pick(12) != 0;
        if (pick(15) == 0 && mouse_screen_w > 0) { game_mouse_x = pick(mouse_screen_w); game_mouse_y = pick(mouse_screen_h); }
        if (pick(40) == 0) gameseq_state_cur = pick(2) ? 4 : (int)pick(3);
        DWORD dms = pick(10) == 0 ? pick(2000) : pick(40);
        tick += dms;
        qpc += (long long)dms * qpf / 1000 + pick(100);
        if (sd) rs_host_keys_controller_frame(); else exp_controller_frame();
        int done = sd ? rs_host_keys_synthetic_done() : ExpControllerSyntheticDone();
        evf("frame %d: mouse %d %d game %d %d done %d layout %d", f, mouse_x, mouse_y, game_mouse_x, game_mouse_y, done, key_layout);
    }
}

// ---- the pure parsers ----------------------------------------------------------------------------------------------------
static int parsers(unsigned long long seed)
{
    rng = seed * 0xD1B54A32D192ED03ull + 7;
    int bad = 0;
    char out[16];
    for (int code = -5; code < 0x112; code++) {
        char a[8];
        const char *c = KeyNameOf(code, a, sizeof a);
        rs_host_keys_test_key_name(code, out);
        if (strcmp(c, out)) { if (bad++ < 5) printf("KeyNameOf %d: C++ \"%s\" Rust \"%s\"\n", code, c, out); }
    }
    static const char alpha[] = "0xXaAbBfFgGzZ1259 \t;=#\r\nEeSsMouseLeftRightNumpad";
    for (int i = 0; i < 4000; i++) {
        char s[48];
        int n = pick(40);
        if (pick(2)) { std::string nm = rname(); lstrcpynA(s, nm.c_str(), sizeof s); }
        else { for (int k = 0; k < n; k++) s[k] = alpha[pick(sizeof alpha - 1)]; s[n] = 0; }
        if (pick(4) == 0) { size_t l = strlen(s); if (l + 2 < sizeof s) { s[l] = " ;\t="[pick(4)]; s[l + 1] = 'x'; s[l + 2] = 0; } }
        int c = KeyParse(s), p = pad_key_parse(s), r = rs_host_keys_test_key_parse(s);
        if (c != r || c != p) { if (bad++ < 5) printf("KeyParse \"%s\": C++ %d pad %d Rust %d\n", s, c, p, r); }
    }
    for (int i = 0; i < 1500; i++) {
        world_reset(seed * 1000 + i);
        static char sec[8192];
        DWORD n = dt_GetPrivateProfileSectionA("KeyBindings", sec, sizeof sec, "");
        (void)n;
        Bindings a, b;
        memset(&a, 0x55, sizeof a);
        memset(&b, 0x55, sizeof b);
        int ca = KeyParseSection(sec, &a, NULL), cb = rs_host_keys_test_parse_section(sec, &b);
        if (ca != cb || memcmp(&a, &b, sizeof a)) { if (bad++ < 5) printf("KeyParseSection %d: count C++ %d Rust %d, bytes %s\n", i, ca, cb, memcmp(&a, &b, sizeof a) ? "differ" : "same"); }
    }
    return bad;
}

int main(int argc, char **argv)
{
    if (argc < 2) { fprintf(stderr, "usage: host_keys-difftest SEED [MUTANT] [FAULT] [-v]\n"); return 2; }
    unsigned long long seed = _strtoui64(argv[1], NULL, 10);
    int mutant = argc > 2 ? atoi(argv[2]) : 0, fault = argc > 3 ? atoi(argv[3]) : 0;
    verbose = argc > 4 && !strcmp(argv[4], "-v");
    rs_host_keys_test_reset(fault, mutant);
    // modern/keys.cpp reads no fault key; the Rust's is set directly (rs_host_keys_test_reset), so ini reads match.
    run_side(0, seed);
    run_side(1, seed);
    size_t n = ev[0].size() > ev[1].size() ? ev[0].size() : ev[1].size();
    int diff = -1;
    for (size_t i = 0; i < n; i++) {
        const char *a = i < ev[0].size() ? ev[0][i].c_str() : "(end)", *b = i < ev[1].size() ? ev[1][i].c_str() : "(end)";
        if (verbose) printf("%5zu %s%s\n", i, a, strcmp(a, b) ? "   <> " : "");
        if (strcmp(a, b)) { if (diff < 0) diff = (int)i; if (verbose) printf("      Rust: %s\n", b); }
    }
    int pbad = parsers(seed);
    int lines = 0;
    for (size_t i = 0; i < ev[0].size(); i++) lines += !strncmp(ev[0][i].c_str(), "log ", 4) + !strncmp(ev[0][i].c_str(), "exp ", 4);
    if (diff >= 0) {
        printf("seed %llu: DIFFER at event %d: C++ \"%s\" Rust \"%s\"\n", seed, diff,
               diff < (int)ev[0].size() ? ev[0][diff].c_str() : "(end)", diff < (int)ev[1].size() ? ev[1][diff].c_str() : "(end)");
        return 1;
    }
    if (pbad) { printf("seed %llu: parsers DIFFER (%d)\n", seed, pbad); return 1; }
    printf("seed %llu: same (%zu events, %d log lines; parsers same)\n", seed, ev[0].size(), lines);
    return 0;
}
