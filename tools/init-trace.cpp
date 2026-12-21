// The order a program's functions are first entered in, observed by running it (Rust port round 13, start-up device,
// helper_b, 2026-12-21; src/rust/notes/startup.md). Not original code. Built and run by tools/init-trace.mjs.
//
// usage: init-trace EXE LISTFILE
//   LISTFILE: one hexadecimal RVA per line; the last one is where the run ends (WinMain). The exe is started as a
//   debuggee, gets an int3 at every RVA, and each hit prints "HIT <line index>" and puts the byte back. At the last RVA
//   the process is ended before that function runs, so no window opens and no game code runs. 64-bit exes only.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static unsigned long long rva[4096];
static unsigned char old[4096];
static int n;

int main(int argc, char **argv)
{
    if (argc != 3)
        return 2;
    FILE *f = fopen(argv[2], "r");
    while (f && n < 4096 && fscanf(f, "%llx", &rva[n]) == 1)
        n++;
    if (!n)
        return 2;
    fclose(f);
    char cmd[2 * MAX_PATH], dir[MAX_PATH];
    snprintf(cmd, sizeof cmd, "\"%s\"", argv[1]);
    lstrcpynA(dir, argv[1], MAX_PATH);
    char *s = strrchr(dir, '\\');
    if (s)
        *s = 0;
    STARTUPINFOA si = {sizeof si};
    PROCESS_INFORMATION pi;
    if (!CreateProcessA(argv[1], cmd, NULL, NULL, FALSE, DEBUG_ONLY_THIS_PROCESS, NULL, s ? dir : NULL, &si, &pi)) {
        fprintf(stderr, "CreateProcess failed: %lu\n", GetLastError());
        return 1;
    }
    unsigned long long base = 0;
    DEBUG_EVENT e;
    int hits = 0;
    while (WaitForDebugEvent(&e, 60000)) {
        DWORD how = DBG_CONTINUE;
        if (e.dwDebugEventCode == CREATE_PROCESS_DEBUG_EVENT) {
            base = (unsigned long long)e.u.CreateProcessInfo.lpBaseOfImage;
            if (e.u.CreateProcessInfo.hFile)
                CloseHandle(e.u.CreateProcessInfo.hFile);
            for (int i = 0; i < n; i++) {
                void *p = (void *)(base + rva[i]);
                DWORD prot;
                const unsigned char cc = 0xcc;
                if (!ReadProcessMemory(pi.hProcess, p, &old[i], 1, NULL) || !VirtualProtectEx(pi.hProcess, p, 1, PAGE_EXECUTE_READWRITE, &prot)
                    || !WriteProcessMemory(pi.hProcess, p, &cc, 1, NULL)) {
                    fprintf(stderr, "no breakpoint at %llx: %lu\n", rva[i], GetLastError());
                    TerminateProcess(pi.hProcess, 1);
                    return 1;
                }
            }
        } else if (e.dwDebugEventCode == LOAD_DLL_DEBUG_EVENT) {
            if (e.u.LoadDll.hFile)
                CloseHandle(e.u.LoadDll.hFile);
        } else if (e.dwDebugEventCode == EXCEPTION_DEBUG_EVENT) {
            const EXCEPTION_RECORD &r = e.u.Exception.ExceptionRecord;
            int at = -1;
            if (r.ExceptionCode == EXCEPTION_BREAKPOINT)
                for (int i = 0; i < n; i++)
                    if ((unsigned long long)r.ExceptionAddress == base + rva[i])
                        at = i;
            if (at >= 0) {
                printf("HIT %d\n", at);
                hits++;
                if (at == n - 1) {
                    fflush(stdout);
                    TerminateProcess(pi.hProcess, 0);
                    return 0;
                }
                WriteProcessMemory(pi.hProcess, r.ExceptionAddress, &old[at], 1, NULL);
                FlushInstructionCache(pi.hProcess, r.ExceptionAddress, 1);
                HANDLE t = OpenThread(THREAD_ALL_ACCESS, FALSE, e.dwThreadId);
                CONTEXT c;
                c.ContextFlags = CONTEXT_CONTROL;
                GetThreadContext(t, &c);
                c.Rip = (unsigned long long)r.ExceptionAddress;
                SetThreadContext(t, &c);
                CloseHandle(t);
            } else if (r.ExceptionCode != EXCEPTION_BREAKPOINT) {   // the loader's own int3 goes on
                how = DBG_EXCEPTION_NOT_HANDLED;
                if (!e.u.Exception.dwFirstChance)
                    fprintf(stderr, "exception %lx at rva %llx\n", r.ExceptionCode, (unsigned long long)r.ExceptionAddress - base);
            }
        } else if (e.dwDebugEventCode == EXIT_PROCESS_DEBUG_EVENT) {
            fprintf(stderr, "the process ended (%lx) before the last address, %d hits\n", e.u.ExitProcess.dwExitCode, hits);
            return 1;
        }
        ContinueDebugEvent(e.dwProcessId, e.dwThreadId, how);
    }
    fprintf(stderr, "no event for 60 s\n");
    TerminateProcess(pi.hProcess, 1);
    return 1;
}
