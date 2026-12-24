// registry_dump.cpp - the public modern_Reg* names of the 64-bit FIXED_BUILD builds, over registry.cpp's bodies (cpp_modern_Reg*), with [Debug]
// RegistryDump (1: read-only, 2: with writes into [Registry]): at the layer's first call a probe through the public names (every value the layer
// serves, the [Registry] keys of the ini, the buffer shapes, the sub keys, a full handle table), then every call the game makes, to
// registry-dump.txt beside the exe (no time stamps; real handles print as "real"). Round 5, 2026-12-15 (src/rust/notes/registry.md). Not original code.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include "modern/modern.h"
#include "modern/registry_dump.h"

#ifdef REGISTRY_WRAPPED
#include "experimental/experimental.h"
#include "../../summonerfix/screensize.h"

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

#define IMPL(f) cpp_modern_##f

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

#endif // REGISTRY_WRAPPED
