// The Rust port, round 5 (docs/future/rust-port.md, 2026-12-15): the glue of the pilot `registry` (modern/registry.cpp,
// the first host unit in Rust; src/rust/notes/registry.md). Not original code.
//
// In every 64-bit FIXED_BUILD build (REGISTRY_WRAPPED, engine/rust/registry_rust.h) this file defines the public
// modern_Reg* names that vsdk/registry.cpp calls:
//   plain          over registry.cpp's C++ bodies (cpp_modern_Reg*);
//   --rust         over the Rust (rs_registry_Reg*, src/rust/pathfinding/src/registry.rs);
//   --rust-check   over both: the Rust first, in its dry mode (it makes no call that changes the world but hands it to
//                  the recorder below), the state written back, then the C++ (its world calls recorded and made); the
//                  results, the state (the fake key table, the cached size, the caller's out-values) and the two lists
//                  of world calls (the real registry, the ini writes, the log lines) are compared. The C++ result is
//                  returned.
// and, in all three, [Debug] RegistryDump (1: read-only, 2: with writes into [Registry]): at the layer's first call a
// probe through the public names (every value the layer serves, the [Registry] keys of the ini, the buffer shapes,
// the sub keys, a full handle table), then every call the game makes, to registry-dump.txt beside the exe. The same
// file from plain and --rust is the pilot's acceptance test (it has no time stamps; real handles print as "real").
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include "modern/modern.h"
#include "engine/rust/registry_rust.h"

#ifdef REGISTRY_WRAPPED
#ifndef RUST_REGISTRY_RETIRED   // round 15 stage 2 (2026-12-23): retired, the Rust has all of it (src/rewire/registry.rs, the alias rows in tools/retire-aliases-screens.mjs)
#include "experimental/experimental.h"
#include "../../summonerfix/screensize.h"
#ifdef RUST_REGISTRY
#include "engine/rust/rust_glue.h"
#endif

// ---- [Debug] RegistryDump --------------------------------------------------------------------------------------------

static int dump_level = -1;   // -1: not read yet
static bool dump_in_probe;
static int dump_lines;
static char dump_path[MAX_PATH];

static void dump_write(const char *fmt, ...)
{
    if (dump_level <= 0 || dump_lines >= 20000)
        return;
    char line[4096];
    va_list ap;
    va_start(ap, fmt);
    int n = _vsnprintf(line, sizeof line - 3, fmt, ap);
    va_end(ap);
    if (n < 0 || n > (int)sizeof line - 3)
        n = (int)sizeof line - 3;
    line[n++] = '\r';
    line[n++] = '\n';
    HANDLE f = CreateFileA(dump_path, FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_ALWAYS, 0, NULL);
    if (f != INVALID_HANDLE_VALUE) {
        DWORD w;
        WriteFile(f, line, (DWORD)n, &w, NULL);
        CloseHandle(f);
    }
    dump_lines++;
}

// A handle as text, the same in every run: the fake handles by index, the predefined keys by name, others "real".
static const char *dump_h(HKEY h)
{
    static char ring[8][24];
    static int k;
    char *b = ring[k++ & 7];
    UINT_PTR v = (UINT_PTR)h;
    if (!h)
        return "NULL";
    if (v >= REGISTRY_FAKE_BASE && v < REGISTRY_FAKE_BASE + 16)
        _snprintf(b, 24, "fake#%u", (unsigned)(v - REGISTRY_FAKE_BASE));
    else if (h == HKEY_CURRENT_USER)
        return "HKCU";
    else if (h == HKEY_LOCAL_MACHINE)
        return "HKLM";
    else
        return "real";
    b[23] = 0;
    return b;
}
static const char *dump_s(const char *s) { return s ? s : "(null)"; }
// Bytes as hex, at most 96.
static const char *dump_hex(const void *p, DWORD n)
{
    static char ring[4][200];
    static int k;
    char *b = ring[k++ & 3];
    int o = 0;
    b[0] = 0;
    if (!p)
        return "(null)";
    for (DWORD i = 0; i < n && i < 96; i++)
        o += _snprintf(b + o, 200 - o, "%02x", ((const unsigned char *)p)[i]);
    if (n > 96)
        _snprintf(b + o, 200 - o, "...");
    b[199] = 0;
    return b;
}
static const char *dump_who() { return dump_in_probe ? "probe" : "game"; }

static void dump_probe();
static void dump_start()
{
    if (dump_level >= 0)
        return;
    dump_level = modern_ini_int("Debug", "RegistryDump", 0);
    if (dump_level <= 0)
        return;
    _snprintf(dump_path, MAX_PATH, "%s\\registry-dump.txt", modern_dir());
    dump_path[MAX_PATH - 1] = 0;
    DeleteFileA(dump_path);
    dump_write("registry dump level %d (modern/rust_registry.cpp)", dump_level);
    dump_in_probe = true;
    dump_probe();
    dump_in_probe = false;
    dump_write("probe end");
}

// ---- The public names --------------------------------------------------------------------------------------------------

#if !defined(RUST_REGISTRY)
#define IMPL(f) cpp_modern_##f
#elif !defined(RUST_REGISTRY_CHECK)
#define IMPL(f) rs_registry_##f
#else
#define IMPL(f) check_##f
static LONG check_RegOpenKeyExA(HKEY h, LPCSTR sub, DWORD opt, REGSAM sam, PHKEY out);
static LONG check_RegCreateKeyExA(HKEY h, LPCSTR sub, DWORD res, LPSTR cls, DWORD opt, REGSAM sam, LPSECURITY_ATTRIBUTES sa,
                                  PHKEY out, LPDWORD disp);
static LONG check_RegQueryValueExA(HKEY h, LPCSTR name, LPDWORD reserved, LPDWORD type, LPBYTE data, LPDWORD cb);
static LONG check_RegSetValueExA(HKEY h, LPCSTR name, DWORD reserved, DWORD type, const BYTE *data, DWORD cb);
static LONG check_RegDeleteValueA(HKEY h, LPCSTR name);
static LONG check_RegDeleteKeyA(HKEY h, LPCSTR sub);
static LONG check_RegCloseKey(HKEY h);
#endif

LONG WINAPI modern_RegOpenKeyExA(HKEY h, LPCSTR sub, DWORD opt, REGSAM sam, PHKEY out)
{
    dump_start();
    LONG r = IMPL(RegOpenKeyExA)(h, sub, opt, sam, out);
    dump_write("%s open %s \"%s\" opt %lu sam %lx -> %ld %s", dump_who(), dump_h(h), dump_s(sub), opt, (unsigned long)sam, r,
               r == ERROR_SUCCESS && out ? dump_h(*out) : "-");
    return r;
}

LONG WINAPI modern_RegCreateKeyExA(HKEY h, LPCSTR sub, DWORD res, LPSTR cls, DWORD opt, REGSAM sam, LPSECURITY_ATTRIBUTES sa,
                                   PHKEY out, LPDWORD disp)
{
    dump_start();
    LONG r = IMPL(RegCreateKeyExA)(h, sub, res, cls, opt, sam, sa, out, disp);
    dump_write("%s create %s \"%s\" class \"%s\" opt %lu sam %lx -> %ld %s disp %s %lx", dump_who(), dump_h(h), dump_s(sub),
               dump_s(cls), opt, (unsigned long)sam, r, r == ERROR_SUCCESS && out ? dump_h(*out) : "-", disp ? "set" : "NULL",
               disp ? *disp : 0);
    return r;
}

LONG WINAPI modern_RegQueryValueExA(HKEY h, LPCSTR name, LPDWORD reserved, LPDWORD type, LPBYTE data, LPDWORD cb)
{
    dump_start();
    DWORD cap = cb ? *cb : 0;
    LONG r = IMPL(RegQueryValueExA)(h, name, reserved, type, data, cb);
    DWORD got = cb ? *cb : 0;
    dump_write("%s query %s \"%s\" type %s data %s cb %s cap %lu -> %ld type %lu cb %lu data %s", dump_who(), dump_h(h),
               dump_s(name), type ? "set" : "NULL", data ? "set" : "NULL", cb ? "set" : "NULL", cap, r, type ? *type : 0, got,
               r == ERROR_SUCCESS && data ? dump_hex(data, got < cap ? got : cap) : "-");
    return r;
}

LONG WINAPI modern_RegSetValueExA(HKEY h, LPCSTR name, DWORD reserved, DWORD type, const BYTE *data, DWORD cb)
{
    dump_start();
    LONG r = IMPL(RegSetValueExA)(h, name, reserved, type, data, cb);
    dump_write("%s set %s \"%s\" type %lu cb %lu data %s -> %ld", dump_who(), dump_h(h), dump_s(name), type, cb, dump_hex(data, cb),
               r);
    return r;
}

LONG WINAPI modern_RegDeleteValueA(HKEY h, LPCSTR name)
{
    dump_start();
    LONG r = IMPL(RegDeleteValueA)(h, name);
    dump_write("%s delete value %s \"%s\" -> %ld", dump_who(), dump_h(h), dump_s(name), r);
    return r;
}

LONG WINAPI modern_RegDeleteKeyA(HKEY h, LPCSTR sub)
{
    dump_start();
    LONG r = IMPL(RegDeleteKeyA)(h, sub);
    dump_write("%s delete key %s \"%s\" -> %ld", dump_who(), dump_h(h), dump_s(sub), r);
    return r;
}

LONG WINAPI modern_RegCloseKey(HKEY h)
{
    dump_start();
    LONG r = IMPL(RegCloseKey)(h);
    dump_write("%s close %s -> %ld", dump_who(), dump_h(h), r);
    return r;
}

// ---- The probe -----------------------------------------------------------------------------------------------------------

// One value in five buffer shapes; the whole buffer (filled with 0xCC first) is written, so a byte the layer should
// not have touched shows.
static void probe_query(HKEY h, const char *name)
{
    unsigned char buf[64];
    DWORD type, cb;
    memset(buf, 0xCC, sizeof buf);
    type = 0xCCCCCCCC;
    cb = sizeof buf;
    modern_RegQueryValueExA(h, name, NULL, &type, buf, &cb);
    dump_write("probe   buffer %s", dump_hex(buf, sizeof buf));
    cb = 0;
    modern_RegQueryValueExA(h, name, NULL, &type, NULL, &cb);   // the size
    memset(buf, 0xCC, sizeof buf);
    cb = 4;
    modern_RegQueryValueExA(h, name, NULL, NULL, buf, &cb);     // short
    dump_write("probe   buffer %s", dump_hex(buf, 8));
    modern_RegQueryValueExA(h, name, NULL, &type, buf, NULL);   // data without a size
    modern_RegQueryValueExA(h, name, NULL, &type, NULL, NULL);  // the type alone
}

static void probe_set_get(HKEY h, const char *name, DWORD type, const void *data, DWORD cb)
{
    modern_RegSetValueExA(h, name, 0, type, (const BYTE *)data, cb);
    probe_query(h, name);
}

static void dump_probe()
{
    HKEY k = NULL, v = NULL, w = NULL;
    modern_RegOpenKeyExA(HKEY_CURRENT_USER, "Software\\Volition\\Summoner", 0, KEY_QUERY_VALUE, &k);
    static const char *const names[] = {"Resolution Width", "Resolution Height", "Selected Video Card", "Video Card 0",
                                        "Soundcard", "InstallPath", "RESOLUTION width", "soundCARD", "Unknown Value", "",
                                        NULL, "Version\\Major", "Version"};
    for (const char *n : names)
        probe_query(k, n);

    // Every [Registry] key of the ini: from the root key, and from its sub key.
    static char keys[32768];
    GetPrivateProfileStringA("Registry", NULL, "", keys, sizeof keys, modern_ini_path());
    for (const char *p = keys; *p; p += strlen(p) + 1) {
        dump_write("probe ini key \"%s\"", p);
        probe_query(k, p);
        const char *bs = strrchr(p, '\\');
        if (bs) {
            char sub[256];
            _snprintf(sub, sizeof sub, "%.*s", (int)(bs - p), p);
            sub[255] = 0;
            if (modern_RegOpenKeyExA(k, sub, 0, KEY_QUERY_VALUE, &v) == ERROR_SUCCESS) {
                probe_query(v, bs + 1);
                modern_RegCloseKey(v);
            }
        }
    }

    // Sub keys: from the root key, from a fake parent, nested, the marker anywhere, a long path.
    static const char *const paths[] = {"Software\\Volition\\Summoner\\Version", "SOFTWARE\\VOLITION\\SUMMONER",
                                        "Other\\Volition\\SummonerX\\Deep", "volition\\summoner\\", "volition\\summone",
                                        "Software\\Volition", ""};
    for (const char *p : paths) {
        if (modern_RegOpenKeyExA(HKEY_CURRENT_USER, p, 0, KEY_QUERY_VALUE, &v) == ERROR_SUCCESS) {
            probe_query(v, "Major");
            modern_RegCloseKey(v);
        }
    }
    if (modern_RegOpenKeyExA(HKEY_LOCAL_MACHINE, "SOFTWARE\\Volition\\Summoner", 0, KEY_QUERY_VALUE, &v) == ERROR_SUCCESS)
        modern_RegCloseKey(v);
    modern_RegOpenKeyExA(k, NULL, 0, KEY_QUERY_VALUE, &v);
    probe_query(v, "Resolution Width");   // a sub of "" again: still the root
    modern_RegCloseKey(v);
    if (modern_RegOpenKeyExA(k, "Version", 0, KEY_QUERY_VALUE, &v) == ERROR_SUCCESS) {
        probe_query(v, "Minor");
        probe_query(v, "Resolution Width");   // not the root: [Registry] "Version\Resolution Width"
        if (modern_RegOpenKeyExA(v, "Deeper\\Still", 0, KEY_QUERY_VALUE, &w) == ERROR_SUCCESS) {
            probe_query(w, "Value");
            modern_RegCloseKey(w);
        }
        modern_RegOpenKeyExA(v, NULL, 0, KEY_QUERY_VALUE, &w);
        modern_RegCloseKey(w);
        modern_RegCloseKey(v);
    }
    char longp[400];
    memset(longp, 'L', sizeof longp);
    memcpy(longp, "Software\\Volition\\Summoner\\", 27);
    longp[150] = '\\';
    longp[399] = 0;
    if (modern_RegOpenKeyExA(HKEY_CURRENT_USER, longp, 0, KEY_QUERY_VALUE, &v) == ERROR_SUCCESS) {
        probe_query(v, longp + 300);
        if (modern_RegOpenKeyExA(v, longp + 200, 0, KEY_QUERY_VALUE, &w) == ERROR_SUCCESS) {
            probe_query(w, "x");
            modern_RegCloseKey(w);
        }
        modern_RegCloseKey(v);
    }

    // The table full: 15 more handles fit beside k, the 16th fails.
    HKEY many[17];
    int got = 0;
    for (int i = 0; i < 17; i++)
        if (modern_RegOpenKeyExA(HKEY_CURRENT_USER, "Software\\Volition\\Summoner", 0, KEY_QUERY_VALUE, &many[got]) == ERROR_SUCCESS)
            got++;
    for (int i = 0; i < got; i++)
        modern_RegCloseKey(many[i]);

    // Create (with and without a disposition) and delete key: answered without the registry.
    DWORD disp;
    if (modern_RegCreateKeyExA(HKEY_CURRENT_USER, "Software\\Volition\\Summoner\\Probe", 0, (LPSTR) "", 0, KEY_ALL_ACCESS, NULL, &v,
                               &disp) == ERROR_SUCCESS)
        modern_RegCloseKey(v);
    if (modern_RegCreateKeyExA(k, "Probe2", 0, NULL, 0, KEY_ALL_ACCESS, NULL, &v, NULL) == ERROR_SUCCESS)
        modern_RegCloseKey(v);
    modern_RegDeleteKeyA(HKEY_CURRENT_USER, "Software\\Volition\\Summoner\\Probe");
    modern_RegDeleteKeyA(k, "Probe2");

    // One key outside the game's (read only): the real registry.
    if (modern_RegOpenKeyExA(HKEY_CURRENT_USER, "Control Panel\\Desktop", 0, KEY_QUERY_VALUE, &v) == ERROR_SUCCESS) {
        DWORD type = 0, cb = 0;
        modern_RegQueryValueExA(v, "WheelScrollLines", NULL, &type, NULL, &cb);
        modern_RegCloseKey(v);
    }

    if (dump_level >= 2) {
        // Writes into [Registry] (the caller restores the ini), read back, deleted, read again.
        static const char *const wnames[] = {"RegDumpProbe\\Dword", "RegDumpProbe\\Short", "RegDumpProbe\\Sz",
                                             "RegDumpProbe\\SzNoTerm", "RegDumpProbe\\Expand", "RegDumpProbe\\Bin",
                                             "RegDumpProbe\\Empty", "RegDumpProbe\\Multi", "RegDumpProbe\\Long"};
        DWORD dw = 0x12345678;
        static const unsigned char bin[] = {0x00, 0x01, 0x7f, 0x80, 0xff};
        static char longs[1500];
        memset(longs, 'z', sizeof longs - 1);
        probe_set_get(k, wnames[0], REG_DWORD, &dw, 4);
        probe_set_get(k, wnames[1], REG_DWORD, &dw, 2);
        probe_set_get(k, wnames[2], REG_SZ, "hello", 6);
        probe_set_get(k, wnames[3], REG_SZ, "hello", 5);
        probe_set_get(k, wnames[4], REG_EXPAND_SZ, "%PATH%x", 8);
        probe_set_get(k, wnames[5], REG_BINARY, bin, sizeof bin);
        probe_set_get(k, wnames[6], REG_SZ, "", 0);
        probe_set_get(k, wnames[7], REG_MULTI_SZ, "a\0b\0", 5);
        probe_set_get(k, wnames[8], REG_BINARY, longs, sizeof longs);
        for (const char *n : wnames) {
            modern_RegDeleteValueA(k, n);
            probe_query(k, n);
        }
        if (modern_RegOpenKeyExA(k, "RegDumpProbe", 0, KEY_ALL_ACCESS, &v) == ERROR_SUCCESS) {
            probe_set_get(v, "Nested", REG_DWORD, &dw, 4);
            probe_query(k, "RegDumpProbe\\Nested");
            modern_RegDeleteValueA(v, "Nested");
            probe_query(v, "Nested");
            modern_RegCloseKey(v);
        }
    }
    modern_RegCloseKey(k);
}

// ---- The Rust's shims (the host's functions stay C++) ----------------------------------------------------------------

#ifdef RUST_REGISTRY
extern "C" {
bool registry_host() { return modern_host(); }
void registry_ini_str(const char *section, const char *key, const char *def, char *out, int size)
{
    modern_ini_str(section, key, def, out, size);
}
int registry_ini_int(const char *section, const char *key, int def) { return modern_ini_int(section, key, def); }
const char *registry_dir() { return modern_dir(); }
const char *registry_ini_path() { return modern_ini_path(); }
void registry_log(const char *text) { modern_log("%s", text); }
void registry_display_size(int scale, int *w, int *h)
{
    if (scale)
        DisplaySizeForScreenScaled(scale, w, h);
    else
        DisplaySizeForScreen(w, h);
}
}

// ---- Counters and the report ----------------------------------------------------------------------------------------

static const char *const fn_names[RS_REGISTRY_COUNT] = {
    "RegOpenKeyExA", "RegCreateKeyExA", "RegQueryValueExA", "RegSetValueExA", "RegDeleteValueA", "RegDeleteKeyA", "RegCloseKey",
    "read_size", "fake_index", "resolve_game_key", "make_fake", "store_name", "return_value", "return_dword", "return_string",
    "query_config_value", "query_stored_value"};
RG_COUNTERS(RS_REGISTRY_COUNT);
RG_MODULE(M, "registry", RS_REGISTRY_COUNT, fn_names, rs_registry_counters, NULL);
// Seven per line (the public functions, then the helpers, which only the Rust counts: the C++ counts its outermost
// public calls); one NOT CALLED line for the functions neither side ran.
static const rg_report_fmt fmt = {7, true, false, NULL, NULL, NULL, NULL, RG_NC_BOTH, false, NULL, NULL, false};
#ifdef RUST_REGISTRY_CHECK
static const bool check = true;
#else
static const bool check = false;
#endif
static void report_at_exit() { rg_report(&M, &fmt, check, "at exit", NULL); }

void rust_registry_frame()
{
    static rg_ticker t;
    int r = rg_tick(&t, report_at_exit);
    if (r == 1)
        exp_log("rust registry: %s (the host unit modern/registry.cpp; Win32 through windows-sys)",
                check ? "check mode (--rust-check)" : "--rust");
    if (r == 2)
        rg_report(&M, &fmt, check, "5 s", NULL);
}
void rust_registry_level_loaded() {}

// ---- Check mode ---------------------------------------------------------------------------------------------------------

#ifdef RUST_REGISTRY_CHECK
// The world calls of one comparison, per side, as text (the Rust's are not made; the C++'s are made after recording).
static struct {
    bool on;
    char text[2][16384];
    int n[2];
    bool pass[2];   // a call went to the real registry: the C++ made it, so the results are not compared
} rec;

extern "C" void registry_rec(int side, int kind, const void *h, const char *a, const char *b, unsigned x, unsigned y,
                             const void *data, unsigned cb)
{
    if (!rec.on || side < 0 || side > 1)
        return;
    if (kind >= REGISTRY_REC_OPEN && kind <= REGISTRY_REC_CLOSE)
        rec.pass[side] = true;
    char line[3000];
    int n = _snprintf(line, sizeof line, "[%d %s \"%s\" \"%s\" %x %x %u %s]", kind, dump_h((HKEY)h), a ? a : "(null)",
                      b ? b : "(null)", x, y, cb,
                      kind == REGISTRY_REC_WRITE_INI ? (data ? (const char *)data : "(null)") : dump_hex(data, cb));
    if (n < 0 || n >= (int)sizeof line)
        n = (int)sizeof line - 1;
    line[n] = 0;
    int room = (int)sizeof rec.text[side] - 1 - rec.n[side];
    if (room > 0) {
        int k = n < room ? n : room;
        memcpy(rec.text[side] + rec.n[side], line, k);
        rec.n[side] += k;
        rec.text[side][rec.n[side]] = 0;
    }
}

LONG WINAPI registry_cpp_RegOpenKeyExA(HKEY h, LPCSTR sub, DWORD opt, REGSAM sam, PHKEY out)
{
    registry_rec(1, REGISTRY_REC_OPEN, h, sub, NULL, opt, sam, NULL, 0);
    return RegOpenKeyExA(h, sub, opt, sam, out);
}
LONG WINAPI registry_cpp_RegCreateKeyExA(HKEY h, LPCSTR sub, DWORD res, LPSTR cls, DWORD opt, REGSAM sam, LPSECURITY_ATTRIBUTES sa,
                                         PHKEY out, LPDWORD disp)
{
    registry_rec(1, REGISTRY_REC_CREATE, h, sub, cls, opt, sam, NULL, res);
    return RegCreateKeyExA(h, sub, res, cls, opt, sam, sa, out, disp);
}
LONG WINAPI registry_cpp_RegQueryValueExA(HKEY h, LPCSTR name, LPDWORD reserved, LPDWORD type, LPBYTE data, LPDWORD cb)
{
    registry_rec(1, REGISTRY_REC_QUERY, h, name, NULL, 0, 0, NULL, 0);
    return RegQueryValueExA(h, name, reserved, type, data, cb);
}
LONG WINAPI registry_cpp_RegSetValueExA(HKEY h, LPCSTR name, DWORD reserved, DWORD type, const BYTE *data, DWORD cb)
{
    registry_rec(1, REGISTRY_REC_SET, h, name, NULL, type, reserved, data, cb);
    return RegSetValueExA(h, name, reserved, type, data, cb);
}
LONG WINAPI registry_cpp_RegDeleteValueA(HKEY h, LPCSTR name)
{
    registry_rec(1, REGISTRY_REC_DELETE_VALUE, h, name, NULL, 0, 0, NULL, 0);
    return RegDeleteValueA(h, name);
}
LONG WINAPI registry_cpp_RegDeleteKeyA(HKEY h, LPCSTR sub)
{
    registry_rec(1, REGISTRY_REC_DELETE_KEY, h, sub, NULL, 0, 0, NULL, 0);
    return RegDeleteKeyA(h, sub);
}
LONG WINAPI registry_cpp_RegCloseKey(HKEY h)
{
    registry_rec(1, REGISTRY_REC_CLOSE, h, NULL, NULL, 0, 0, NULL, 0);
    return RegCloseKey(h);
}
BOOL WINAPI registry_cpp_WritePrivateProfileStringA(LPCSTR section, LPCSTR key, LPCSTR val, LPCSTR path)
{
    // The unit writes only [Registry]; another section would show as a difference in the key.
    char k[600];
    if (section && strcmp(section, "Registry")) {
        _snprintf(k, sizeof k, "[%s]%s", section, key ? key : "(null)");
        k[sizeof k - 1] = 0;
        registry_rec(1, REGISTRY_REC_WRITE_INI, NULL, k, val, 0, 0, path, 0);
    } else {
        registry_rec(1, REGISTRY_REC_WRITE_INI, NULL, key, val, 0, 0, path, 0);
    }
    return WritePrivateProfileStringA(section, key, val, path);
}
void registry_cpp_log(const char *fmt, ...)
{
    char text[4096];
    va_list ap;
    va_start(ap, fmt);
    int n = _vsnprintf(text, sizeof text - 1, fmt, ap);
    va_end(ap);
    if (n < 0 || n >= (int)sizeof text - 1)
        text[sizeof text - 1] = 0;
    registry_rec(1, REGISTRY_REC_LOG, NULL, text, NULL, 0, 0, NULL, 0);
    modern_log("%s", text);
}

static rg_snapshot snap;

// For tools/rust-registry-difftest.mjs: one function's compared calls and differences.
extern "C" void registry_check_counts(int f, unsigned long long *checks, unsigned long long *diffs)
{
    *checks = f >= 0 && f < RS_REGISTRY_COUNT ? M.checks[f] : 0;
    *diffs = f >= 0 && f < RS_REGISTRY_COUNT ? M.diffs[f] : 0;
}

// The common start of a comparison: the state every function can write (the table and the size), the recorder on.
static void check_begin(rg_check *k, int f)
{
    rg_begin(k, &M, f);
    rg_snap_clear(&snap);
    rg_snap_add(&snap, "registry_fake", registry_fake, sizeof registry_fake);
    RG_SNAP_VAR(&snap, registry_reg_width);
    RG_SNAP_VAR(&snap, registry_reg_height);
}
static void check_rust_side()
{
    rg_snap_save(&snap);
    memset(&rec, 0, sizeof rec);
    rec.on = true;
    rs_registry_dry = 1;
}
static void check_cpp_side(int f)
{
    rs_registry_dry = 0;
    rg_snap_mid(&snap);
    M.cpp[f]++;
}
// After the C++: the world calls, then (unless a call went to the real registry) the result and the state.
static void check_end(rg_check *k, long rs, long cpp)
{
    rec.on = false;
    if (strcmp(rec.text[0], rec.text[1])) {
        int i = 0;
        while (rec.text[0][i] && rec.text[0][i] == rec.text[1][i])
            i++;
        int from = i > 40 ? i - 40 : 0;
        rg_note(k, " world calls differ at %d: rs ...%.160s cpp ...%.160s;", i, rec.text[0] + from, rec.text[1] + from);
    }
    if (!rec.pass[0] && !rec.pass[1]) {
        rg_ck_i(k, "result", rs, cpp);
        rg_snap_compare(&snap, k, true);
    } else if (rec.pass[0] != rec.pass[1]) {
        rg_note(k, " real registry rs %d cpp %d;", rec.pass[0], rec.pass[1]);
    }
    if (rg_end(k))
        rg_log_diff(k, "compared calls):%s", k->why);
}

static LONG check_RegOpenKeyExA(HKEY h, LPCSTR sub, DWORD opt, REGSAM sam, PHKEY out)
{
    RG_NESTED(&M, 0, cpp_modern_RegOpenKeyExA(h, sub, opt, sam, out));
    rg_check k;
    check_begin(&k, 0);
    if (out)
        rg_snap_add(&snap, "out", out, sizeof *out);
    check_rust_side();
    LONG r = rs_registry_RegOpenKeyExA(h, sub, opt, sam, out);
    check_cpp_side(0);
    LONG v = cpp_modern_RegOpenKeyExA(h, sub, opt, sam, out);
    check_end(&k, r, v);
    return v;
}

static LONG check_RegCreateKeyExA(HKEY h, LPCSTR sub, DWORD res, LPSTR cls, DWORD opt, REGSAM sam, LPSECURITY_ATTRIBUTES sa,
                                  PHKEY out, LPDWORD disp)
{
    RG_NESTED(&M, 1, cpp_modern_RegCreateKeyExA(h, sub, res, cls, opt, sam, sa, out, disp));
    rg_check k;
    check_begin(&k, 1);
    if (out)
        rg_snap_add(&snap, "out", out, sizeof *out);
    if (disp)
        rg_snap_add(&snap, "disp", disp, sizeof *disp);
    check_rust_side();
    LONG r = rs_registry_RegCreateKeyExA(h, sub, res, cls, opt, sam, sa, out, disp);
    check_cpp_side(1);
    LONG v = cpp_modern_RegCreateKeyExA(h, sub, res, cls, opt, sam, sa, out, disp);
    check_end(&k, r, v);
    return v;
}

static LONG check_RegQueryValueExA(HKEY h, LPCSTR name, LPDWORD reserved, LPDWORD type, LPBYTE data, LPDWORD cb)
{
    RG_NESTED(&M, 2, cpp_modern_RegQueryValueExA(h, name, reserved, type, data, cb));
    rg_check k;
    check_begin(&k, 2);
    if (type)
        rg_snap_add(&snap, "type", type, sizeof *type);
    if (cb)
        rg_snap_add(&snap, "cb", cb, sizeof *cb);
    if (data && cb && *cb)
        rg_snap_add(&snap, "data", data, *cb < 16384 ? *cb : 16384);
    check_rust_side();
    LONG r = rs_registry_RegQueryValueExA(h, name, reserved, type, data, cb);
    check_cpp_side(2);
    LONG v = cpp_modern_RegQueryValueExA(h, name, reserved, type, data, cb);
    check_end(&k, r, v);
    return v;
}

static LONG check_RegSetValueExA(HKEY h, LPCSTR name, DWORD reserved, DWORD type, const BYTE *data, DWORD cb)
{
    RG_NESTED(&M, 3, cpp_modern_RegSetValueExA(h, name, reserved, type, data, cb));
    rg_check k;
    check_begin(&k, 3);
    check_rust_side();
    LONG r = rs_registry_RegSetValueExA(h, name, reserved, type, data, cb);
    check_cpp_side(3);
    LONG v = cpp_modern_RegSetValueExA(h, name, reserved, type, data, cb);
    check_end(&k, r, v);
    return v;
}

static LONG check_RegDeleteValueA(HKEY h, LPCSTR name)
{
    RG_NESTED(&M, 4, cpp_modern_RegDeleteValueA(h, name));
    rg_check k;
    check_begin(&k, 4);
    check_rust_side();
    LONG r = rs_registry_RegDeleteValueA(h, name);
    check_cpp_side(4);
    LONG v = cpp_modern_RegDeleteValueA(h, name);
    check_end(&k, r, v);
    return v;
}

static LONG check_RegDeleteKeyA(HKEY h, LPCSTR sub)
{
    RG_NESTED(&M, 5, cpp_modern_RegDeleteKeyA(h, sub));
    rg_check k;
    check_begin(&k, 5);
    check_rust_side();
    LONG r = rs_registry_RegDeleteKeyA(h, sub);
    check_cpp_side(5);
    LONG v = cpp_modern_RegDeleteKeyA(h, sub);
    check_end(&k, r, v);
    return v;
}

static LONG check_RegCloseKey(HKEY h)
{
    RG_NESTED(&M, 6, cpp_modern_RegCloseKey(h));
    rg_check k;
    check_begin(&k, 6);
    check_rust_side();
    LONG r = rs_registry_RegCloseKey(h);
    check_cpp_side(6);
    LONG v = cpp_modern_RegCloseKey(h);
    check_end(&k, r, v);
    return v;
}
#else
// --rust without the check: the recorder is never on.
extern "C" void registry_rec(int, int, const void *, const char *, const char *, unsigned, unsigned, const void *, unsigned) {}
#endif // RUST_REGISTRY_CHECK

#endif // RUST_REGISTRY
#endif // RUST_REGISTRY_RETIRED
#endif // REGISTRY_WRAPPED
