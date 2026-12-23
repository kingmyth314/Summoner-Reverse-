// The experimental build's switches and log (include/experimental/experimental.h). Not part of Sum.exe: compiled
// only for link-build --config experimental.
#include <windows.h>
#include <stdio.h>
#include <stdarg.h>
#include <string.h>
#include "experimental/experimental.h"

#if defined(FIXED_BUILD) && !defined(RUST_HOST_FEATURES_RETIRED)   // RETIRED: --retire host_features (features_host.md)

// <exe folder>\<name>
static void exp_path(const char *name, char *out, int n)
{
    char *slash;
    if (!GetModuleFileNameA(NULL, out, n))
        out[0] = 0;
    out[n - 1] = 0;
    slash = strrchr(out, '\\');
    if (slash)
        slash[1] = 0;
    else
        out[0] = 0;
    if ((int)(strlen(out) + strlen(name)) < n)
        strcat(out, name);
}

static const char *exp_ini()
{
    static char path[MAX_PATH];
    if (!path[0])
        exp_path("summonerfix.ini", path, MAX_PATH);
    return path;
}

int EXP_CPP(exp_ini_int)(const char *section, const char *key, int def)
{
    return (int)GetPrivateProfileIntA(section, key, def, exp_ini());
}

int EXP_CPP(exp_ini_string)(const char *section, const char *key, const char *def, char *out, int n)
{
    return (int)GetPrivateProfileStringA(section, key, def, out, n, exp_ini());
}

int EXP_CPP(exp_fix_opt_in)(const char *key)
{
    return exp_ini_int("Fixes", "Enabled", 1) != 0 && exp_ini_int("Fixes", key, 0) != 0;
}

#ifdef RUST_HOST_FEATURES
// The C++ reference of exp_log; the public variadic exp_log is the glue's (modern/rust_features.cpp), which picks the host.
void cpp_exp_vlog(const char *fmt, va_list ap)
#else
void exp_log(const char *fmt, ...)
#endif
{
    static int enabled = -1;
    static char path[MAX_PATH];
    char line[1024];
#ifndef RUST_HOST_FEATURES
    va_list ap;
#endif
    FILE *f;

    if (enabled < 0) {
        enabled = exp_ini_int("Debug", "ExperimentalLog", 0) != 0;
        exp_path("experimental.log", path, MAX_PATH);
    }
    if (!enabled)
        return;
#ifndef RUST_HOST_FEATURES
    va_start(ap, fmt);
#endif
    _vsnprintf(line, sizeof line - 1, fmt, ap);
#ifndef RUST_HOST_FEATURES
    va_end(ap);
#endif
    line[sizeof line - 1] = 0;
    f = fopen(path, "a");
    if (f) {
        fprintf(f, "%lu %s\n", (unsigned long)GetTickCount(), line);
        fclose(f);
    }
}

#endif // FIXED_BUILD
