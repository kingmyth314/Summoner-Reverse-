// engine/rust/registry_rust.h - the Rust port's pilot `registry` (round 5, 2026-12-15; src/rust/notes/registry.md):
// modern/registry.cpp in Rust (src/rust/pathfinding/src/registry.rs). Not original source. Used by modern/registry.cpp
// (its data and the C++ reference bodies) and modern/rust_registry.cpp (the public names, the shims, the check, the
// dump).
#ifndef ENGINE_RUST_REGISTRY_RUST_H
#define ENGINE_RUST_REGISTRY_RUST_H

#include <windows.h>
#include <stddef.h>

// The 64-bit builds with FIXED_BUILD (the player builds): registry.cpp's seven public functions are its C++ bodies
// cpp_modern_Reg*, and rust_registry.cpp defines the public modern_Reg* names over them (plain), over the Rust
// (--rust) or over both (--rust-check), with the [Debug] RegistryDump recorder in every one of them.
#if defined(MODERN_BUILD) && defined(_WIN64) && defined(FIXED_BUILD)
#define REGISTRY_WRAPPED 1
#endif

#define REGISTRY_FAKE_BASE 0x5EED0000u   // registry.cpp's FAKE_BASE and MAX_FAKE
#define REGISTRY_MAX_FAKE 16

#ifdef REGISTRY_WRAPPED
LONG WINAPI cpp_modern_RegOpenKeyExA(HKEY h, LPCSTR sub, DWORD opt, REGSAM sam, PHKEY out);
LONG WINAPI cpp_modern_RegCreateKeyExA(HKEY h, LPCSTR sub, DWORD res, LPSTR cls, DWORD opt, REGSAM sam,
                                       LPSECURITY_ATTRIBUTES sa, PHKEY out, LPDWORD disp);
LONG WINAPI cpp_modern_RegQueryValueExA(HKEY h, LPCSTR name, LPDWORD reserved, LPDWORD type, LPBYTE data, LPDWORD cb);
LONG WINAPI cpp_modern_RegSetValueExA(HKEY h, LPCSTR name, DWORD reserved, DWORD type, const BYTE *data, DWORD cb);
LONG WINAPI cpp_modern_RegDeleteValueA(HKEY h, LPCSTR name);
LONG WINAPI cpp_modern_RegDeleteKeyA(HKEY h, LPCSTR sub);
LONG WINAPI cpp_modern_RegCloseKey(HKEY h);
#endif

#ifdef RUST_REGISTRY
// registry.cpp's table of the handles it gives for the game's key (a size and offset assert on both sides).
struct registry_fake_key {
    bool used;
    char sub[128];   // the path below Software\Volition\Summoner, "" for the key itself
};
static_assert(sizeof(registry_fake_key) == 129, "registry_fake_key: the Rust's FakeKey is 129 bytes");
static_assert(offsetof(registry_fake_key, sub) == 1, "registry_fake_key::sub");

extern "C" {
// The data (C++'s, defined by registry.cpp under RUST_REGISTRY; the Rust reads and writes it).
extern registry_fake_key registry_fake[REGISTRY_MAX_FAKE];
extern int registry_reg_width, registry_reg_height;

// The Rust (src/rust/pathfinding/src/registry.rs).
extern unsigned long long rs_registry_counters[17];
extern int rs_registry_dry;
LONG rs_registry_RegOpenKeyExA(HKEY h, LPCSTR sub, DWORD opt, REGSAM sam, PHKEY out);
LONG rs_registry_RegCreateKeyExA(HKEY h, LPCSTR sub, DWORD res, LPSTR cls, DWORD opt, REGSAM sam, LPSECURITY_ATTRIBUTES sa,
                                 PHKEY out, LPDWORD disp);
LONG rs_registry_RegQueryValueExA(HKEY h, LPCSTR name, LPDWORD reserved, LPDWORD type, LPBYTE data, LPDWORD cb);
LONG rs_registry_RegSetValueExA(HKEY h, LPCSTR name, DWORD reserved, DWORD type, const BYTE *data, DWORD cb);
LONG rs_registry_RegDeleteValueA(HKEY h, LPCSTR name);
LONG rs_registry_RegDeleteKeyA(HKEY h, LPCSTR sub);
LONG rs_registry_RegCloseKey(HKEY h);
// The pure pieces, for the difftest.
int rs_registry_atoi(const char *s);
unsigned rs_registry_strtoul16(const char *s);
int rs_registry_scan_hex2(const char *s, unsigned *out);
int rs_registry_clamp_scale(int p);
size_t rs_registry_cat3(char *out, size_t cap, const char *a, const char *b, const char *c);

// The glue's shims for the Rust (modern/rust_registry.cpp): the host's functions, which stay C++.
bool registry_host();
void registry_ini_str(const char *section, const char *key, const char *def, char *out, int size);
int registry_ini_int(const char *section, const char *key, int def);
const char *registry_dir();
const char *registry_ini_path();
void registry_log(const char *text);
void registry_display_size(int scale, int *w, int *h);   // scale 0: DisplaySizeForScreen, else ...Scaled
// Check mode: one call that changes the world, from the Rust (side 0, not made) or the C++ (side 1, made).
void registry_rec(int side, int kind, const void *h, const char *a, const char *b, unsigned x, unsigned y, const void *data,
                  unsigned cb);
}
#define RS_REGISTRY_COUNT 17
#define REGISTRY_DRY_RESULT 0x7EED0001
enum { REGISTRY_REC_OPEN = 1, REGISTRY_REC_CREATE, REGISTRY_REC_QUERY, REGISTRY_REC_SET, REGISTRY_REC_DELETE_VALUE,
       REGISTRY_REC_DELETE_KEY, REGISTRY_REC_CLOSE, REGISTRY_REC_WRITE_INI, REGISTRY_REC_LOG };

#ifdef RUST_REGISTRY_CHECK
// registry.cpp's calls that change the world, through the recorder (side 1) and then made.
LONG WINAPI registry_cpp_RegOpenKeyExA(HKEY h, LPCSTR sub, DWORD opt, REGSAM sam, PHKEY out);
LONG WINAPI registry_cpp_RegCreateKeyExA(HKEY h, LPCSTR sub, DWORD res, LPSTR cls, DWORD opt, REGSAM sam,
                                         LPSECURITY_ATTRIBUTES sa, PHKEY out, LPDWORD disp);
LONG WINAPI registry_cpp_RegQueryValueExA(HKEY h, LPCSTR name, LPDWORD reserved, LPDWORD type, LPBYTE data, LPDWORD cb);
LONG WINAPI registry_cpp_RegSetValueExA(HKEY h, LPCSTR name, DWORD reserved, DWORD type, const BYTE *data, DWORD cb);
LONG WINAPI registry_cpp_RegDeleteValueA(HKEY h, LPCSTR name);
LONG WINAPI registry_cpp_RegDeleteKeyA(HKEY h, LPCSTR sub);
LONG WINAPI registry_cpp_RegCloseKey(HKEY h);
BOOL WINAPI registry_cpp_WritePrivateProfileStringA(LPCSTR section, LPCSTR key, LPCSTR val, LPCSTR path);
void registry_cpp_log(const char *fmt, ...);
#endif
#endif // RUST_REGISTRY

#endif
