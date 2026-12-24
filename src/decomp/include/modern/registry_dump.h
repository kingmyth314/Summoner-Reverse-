// modern/registry_dump.h - modern/registry.cpp's bodies under the names cpp_modern_Reg*, and modern/registry_dump.cpp's public names over them, which
// add the [Debug] RegistryDump recorder (round 5, 2026-12-15; 64-bit FIXED_BUILD builds). Not original source.
#ifndef MODERN_REGISTRY_DUMP_H
#define MODERN_REGISTRY_DUMP_H

#include <windows.h>
#include <stddef.h>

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


#endif
