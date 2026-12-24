// cmdline.cpp - Sum.exe v1.40, code 0x53dec0-0x53e514 (vsdk\os\cmdline.cpp)
// Written from the Sum.exe disassembly (build/sum.asm, tools/asm.mjs). Target: VC++ 6.0
// (cl 12.00.8966), /O2 /Ob1. Confidence per function: exact = expect identical code, likely = same
// semantics, small layout risk, unsure = the source shape is a guess.
// Dash Faction (rf::CmdLineParam, rf::CmdArg) was used for names only.

#include <windows.h>
#include <string.h>
#include <stdlib.h>
#include <stdio.h>
#include "vsdk/os/cmdline.h"
#include "vsdk/os/debug.h"
#include "vsdk/os/registry.h"

#ifdef RUST_FILES
// The Rust port, round 7 (module files): the C++ reference bodies are renamed in windows below; in --rust-check
// this unit's world calls go to the glue's recorder (modern/rust_files.cpp, "Check mode"). Not original code.
#include "engine/rust/files_rust.h"
#ifdef RUST_FILES_CHECK
#define GetCommandLineA files_w_GetCommandLineA
#define atexit files_w_atexit
#define new new (files_rec_tag)
#endif
#endif

#ifdef RUST_CONSOLE_SAVES
// The Rust port, round 12 (module console_saves): the reference class of its windows. Not original code.
#include "engine/rust/console_saves_rust.h"
#endif
// ---- .bss, in address order (0x2dc6ea8-0x2dc705b) ------------------------------------------
#ifdef RUST_DATA_ENGINE_AUTO   // data-to-rust
extern CmdArg cmdline_args[MAX_CMDLINE_ARGS];
#else
CmdArg cmdline_args[MAX_CMDLINE_ARGS];          // 0x2dc6ea8
#endif   // data-to-rust
// The list head. Its definition is what produces the four compiler-generated functions at the
// start of the unit (VC6 $E pair plus the atexit destructor thunk):
//   0x53dec0 init_cmdline_params          call 0x53ded0; jmp 0x53def0 (initialiser table 0x5889e8)
//   0x53ded0 cmdline_params_ctor          CmdLineParam(&cmdline_params, NULL, NULL, true)
//   0x53def0 cmdline_params_register_dtor atexit(0x53df00)
//   0x53df00 cmdline_params_dtor          mov ecx, &cmdline_params; jmp ~CmdLineParam
// Confidence: exact (the argument order 0, 0, 1 is pushed as 1, 0, 0).
#ifdef RUST_DATA_ENGINE_HAND   // data-to-rust
extern CmdLineParam cmdline_params __asm__("vsdk_cmdline$_ZL14cmdline_params");
#else
static CmdLineParam cmdline_params(NULL, NULL, true); // 0x2dc7038
#endif   // data-to-rust
#ifdef RUST_DATA_ENGINE_HAND   // the start-up slot of the unit's objects above (engine/rust/startup_rust.h; round 13, data_c)
#include "engine/rust/startup_rust.h"
STARTUP_SLOT(cmdline)
#endif
// Read before cmdline.cpp's own initialiser may have run (other files' parameters register first),
// so it must be zero-initialised .bss, not a constructor-set member.
#ifdef RUST_DATA_ENGINE_AUTO   // data-to-rust
extern bool cmdline_params_initialized __asm__("vsdk_cmdline$_ZL26cmdline_params_initialized");
#else
static bool cmdline_params_initialized;         // 0x2dc7050
#endif   // data-to-rust
#if defined(RUST_FILES) && !defined(RUST_FILES_RETIRED)
// The Rust port, round 7 (module files): the list head's address for the Rust (files.rs). Not original code.
extern "C" CmdLineParam *const files_cmdline_head = &cmdline_params;
#endif
#if defined(RUST_CONSOLE_SAVES) && !defined(RUST_CONSOLE_SAVES_RETIRED)
// The Rust port, round 12 (module console_saves: the constructor and destructor): the head and the flag for the Rust
// (console_saves.rs). Functions, so they answer during the static initialisers too. Not original code.
extern "C" CmdLineParam *console_saves_cmdline_head() { return &cmdline_params; }
extern "C" bool *console_saves_cmdline_initialized() { return &cmdline_params_initialized; }
#endif
#ifdef RUST_DATA_ENGINE_AUTO   // data-to-rust
extern int cmdline_num_args;
extern char cmdline_no_options[4] __asm__("vsdk_cmdline$_ZL18cmdline_no_options");
#else
int cmdline_num_args;                           // 0x2dc7054
// 0x2dc7058: the default passed to os_registry_read_string. It is a .bss address, so it cannot be
// a string literal (VC6 puts "" in initialised .data); a zero-filled char array reads as "".
// Label and size are ours (4 bytes up to the next unit's 0x2dc7060 ccmd object, minus padding).
static char cmdline_no_options[4];              // 0x2dc7058
#endif   // data-to-rust

#ifndef RUST_FILES_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_FILES
#define cmdline_init cpp_cmdline_init
#endif
// 0x53df10  Confidence: exact (the two 1 KB buffers: frame order cmd_line at +0, options at +0x400).
// The second argument is pushed by the only caller (cmdline_read_params, push 0 / push 0) but never
// read. strcpy/strcat are the inline intrinsics (rep movsd/movsb, repne scasb; " " is a 2-byte word
// copy from 0x5abf08).
void cmdline_init(bool check_unknown, int unused)
{
    char cmd_line[1024];
    char options[1024];

    strcpy(cmd_line, GetCommandLineA());
    strcat(cmd_line, " ");
    os_registry_read_string(NULL, "CmdLineOptions", options, cmdline_no_options);
    strcat(cmd_line, options);
    cmdline_parse(cmd_line, check_unknown, true);
    atexit(cmdline_free);
}
#ifdef RUST_FILES
#undef cmdline_init
#endif

#ifdef RUST_FILES
#define cmdline_free cpp_cmdline_free
#endif
// 0x53dfd0  Confidence: exact.
// atexit handler registered above; also called by cmdline_reparse.
void cmdline_free()
{
    CmdLineParam *p;
    for (p = cmdline_params.next; p != &cmdline_params; p = p->next) {
        p->free_arg();
        p->name_found = false;
    }

    for (int i = 0; i < cmdline_num_args; i++) {
        if (cmdline_args[i].arg) {
            delete cmdline_args[i].arg;
            cmdline_args[i].arg = NULL;
        }
    }
    cmdline_num_args = 0;
}
#ifdef RUST_FILES
#undef cmdline_free
#endif

#ifdef RUST_FILES
#define cmdline_parse cpp_cmdline_parse
#endif
// 0x53e030  Confidence: exact.
void cmdline_parse(char *cmd_line, bool check_unknown, bool skip_first)
{
    cmdline_split(cmd_line, skip_first);
    cmdline_match_params();
    if (check_unknown)
        cmdline_check_unknown(cmd_line);
}
#ifdef RUST_FILES
#undef cmdline_parse
#endif

#ifdef RUST_FILES
#define cmdline_split cpp_cmdline_split
#endif
// 0x53e060  Confidence: exact.
// strtok on " \t"; a token holding exactly one '"' (strchr == strrchr) toggles the quoted state, and
// tokens are joined with " " until the closing one. Each finished argument goes into cmdline_args.
// There is no check against MAX_CMDLINE_ARGS (more than 50 arguments overflow the array).
// The four delimiter literals are separate copies in .data (0x5abf1c, 0x5abf20, 0x5abf24 " ",
// 0x5abf28): no string pooling.
void cmdline_split(char *cmd_line, bool skip_first)
{
    bool in_quotes = false;
    char buf[512];

    for (int i = 0; i < MAX_CMDLINE_ARGS; i++) {
        cmdline_args[i].arg = NULL;
        cmdline_args[i].is_done = false;
    }

    buf[0] = 0;
    char *tok = strtok(cmd_line, " \t");
    if (skip_first)
        tok = strtok(NULL, " \t");      // the program name

    while (tok) {
        if (!in_quotes) {
            strcpy(buf, tok);
        } else {
            strcat(buf, " ");
            strcat(buf, tok);
        }

        char *quote = strchr(tok, '"');
        if (quote && quote == strrchr(tok, '"'))
            in_quotes = !in_quotes;

        if (!in_quotes) {
            cmdline_args[cmdline_num_args].arg = new char[strlen(buf) + 1];
            cmdline_args[cmdline_num_args].is_done = false;
            strcpy(cmdline_args[cmdline_num_args].arg, buf);
            cmdline_num_args++;
            buf[0] = 0;
        }

        tok = strtok(NULL, " \t");
    }
}
#ifdef RUST_FILES
#undef cmdline_split
#endif

#ifdef RUST_FILES
#define cmdline_match_params cpp_cmdline_match_params
#endif
// 0x53e1e0  Confidence: exact.
void cmdline_match_params()
{
    for (CmdLineParam *p = cmdline_params.next; p != &cmdline_params; p = p->next) {
        for (int i = 0; i < cmdline_num_args; i++) {
            if (!_stricmp(p->name, cmdline_args[i].arg)) {
                p->name_found = true;
                cmdline_take_argument(p, i);
            }
        }
    }
}
#ifdef RUST_FILES
#undef cmdline_match_params
#endif

#ifdef RUST_FILES
#define cmdline_take_argument cpp_cmdline_take_argument
#endif
// 0x53e250  Confidence: likely (8966 stores is_done after the inline strcpy, the binary inside it).
// The message is formatted into a local buffer and then dropped (the debug print is compiled out),
// so a parameter followed by another option just gets no argument.
// After operator new the argument pointer is reloaded from cmdline_args, so the source reads the
// array each time rather than keeping a local; the length is a signed int (`jle`), the next index a local.
void cmdline_take_argument(CmdLineParam *param, int index)
{
    cmdline_args[index].is_done = true;

    if (param->has_argument) {
        int next = index + 1;
        if (next < cmdline_num_args) {
            char *a = cmdline_args[next].arg;
            if (a[0] == '-') {
                char msg[256];
                sprintf(msg, "Command line parameter %s requires argument, but next argument appears to be option (%s)\n",
                        cmdline_args[index].arg, a);
                return;
            }
            int len = strlen(a);
            if (len > 0) {
                param->arg = new char[len + 1];
                strcpy(param->arg, cmdline_args[next].arg);
                cmdline_args[next].is_done = true;
            }
        }
    }
}
#ifdef RUST_FILES
#undef cmdline_take_argument
#endif

#ifdef RUST_FILES
#define cmdline_check_unknown cpp_cmdline_check_unknown
#endif
// 0x53e310  Confidence: exact (VC6 byte match, match11; was likely) (the found-branch re-tests p against the list head; VC6 may emit
// that from this shape or from a found flag). cmd_line is not used.
// A parameter that takes an argument skips the next entry. Anything else starting with '-' is
// fatal: DebugError(cmdline.cpp, 260).
void cmdline_check_unknown(char *cmd_line)
{
    char msg[256];

    for (int i = 0; i < cmdline_num_args; i++) {
        CmdLineParam *p;
        for (p = cmdline_params.next; p != &cmdline_params; p = p->next) {
            if (!_stricmp(p->name, cmdline_args[i].arg)) {
                if (p->has_argument)
                    i++;
                break;
            }
        }
        if (p == &cmdline_params && cmdline_args[i].arg[0] == '-') {
            sprintf(msg, "Unrecognized command line parameter %s", cmdline_args[i].arg);
            VSDK_ERROR("D:\\projects\\Summoner\\pccode\\vsdk\\os\\cmdline.cpp", 260, msg);
        }
    }
}
#ifdef RUST_FILES
#undef cmdline_check_unknown
#endif
#endif // RUST_FILES_RETIRED

#ifndef RUST_FILES_RETIRED   // round 15 stage 2 (src/rust/notes/s2_system.md)
// 0x53e3c0  Confidence: exact. No reference in the image (dead code).
void cmdline_reparse(char *cmd_line, bool check_unknown)
{
    cmdline_free();
    cmdline_parse(cmd_line, check_unknown, false);
}
#endif // RUST_FILES_RETIRED

// (round 12, console_saves: the reference bodies of the constructor and destructor become CmdLineParam_cs_cpp's; the
// class name is renamed for the definitions' heads only, as the bodies declare CmdLineParam pointers)
#ifndef RUST_CONSOLE_SAVES_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_CONSOLE_SAVES
#define CmdLineParam CmdLineParam_cs_cpp
#endif
// 0x53e3e0  Confidence: exact (store order: the binary writes help and has_argument, reads
// cmdline_params_initialized, then writes name, arg, name_found; VC6 scheduling).
// The first constructor to run (any file's) sets up the circular list head; named parameters
// append themselves at the tail. The head itself has no name and stays unlinked.
CmdLineParam::CmdLineParam(const char *name, const char *help, bool has_argument)
#ifdef RUST_CONSOLE_SAVES
#undef CmdLineParam
#endif
{
    this->name = name;
    this->help = help;
    this->arg = NULL;
    this->name_found = false;
    this->has_argument = has_argument;

    if (!cmdline_params_initialized) {
        cmdline_params.next = &cmdline_params;
        cmdline_params.prev = &cmdline_params;
        cmdline_params_initialized = true;
    }

    if (name) {
        CmdLineParam *tail = cmdline_params.prev;
        next = &cmdline_params;
        tail->next = this;
        prev = tail;
        cmdline_params.prev = this;
    }
}
#endif // RUST_CONSOLE_SAVES_RETIRED

#ifndef RUST_CONSOLE_SAVES_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_CONSOLE_SAVES
#define CmdLineParam CmdLineParam_cs_cpp
#endif
// 0x53e450  Confidence: exact.
// The binary loads prev and next, clears both, then relinks the neighbours, so the source keeps
// them in locals (the stores to this-> come first).
CmdLineParam::~CmdLineParam()
#ifdef RUST_CONSOLE_SAVES
#undef CmdLineParam
#endif
{
    free_arg();
    if (name) {
        CmdLineParam *p = prev;
        CmdLineParam *n = next;
        next = NULL;
        prev = NULL;
        p->next = n;
        n->prev = p;
    }
}
#endif // RUST_CONSOLE_SAVES_RETIRED

#ifndef RUST_FILES_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_FILES
#define CmdLineParam CmdLineParam_files_cpp
#define free_arg cpp_free_arg
#endif
// 0x53e480  Confidence: exact.
void CmdLineParam::free_arg()
{
    if (arg) {
        delete arg;
        arg = NULL;
    }
}
#ifdef RUST_FILES
#undef CmdLineParam
#undef free_arg
#endif

#ifdef RUST_FILES
#define CmdLineParam CmdLineParam_files_cpp
#define found cpp_found
#endif
// 0x53e4a0  Confidence: exact.
bool CmdLineParam::found()
{
    return name_found;
}
#ifdef RUST_FILES
#undef CmdLineParam
#undef found
#endif

#ifdef RUST_FILES
#define CmdLineParam CmdLineParam_files_cpp
#define get_arg_int cpp_get_arg_int
#endif
// 0x53e4b0  Confidence: exact.
int CmdLineParam::get_arg_int()
{
    return atoi(arg);
}
#ifdef RUST_FILES
#undef CmdLineParam
#undef get_arg_int
#endif
#endif // RUST_FILES_RETIRED

#ifndef RUST_FILES_RETIRED   // round 15 stage 2 (src/rust/notes/s2_system.md)
// 0x53e4c0  Confidence: exact (VC6 byte match, match11; was likely) (float or double return: both leave atof's ST0 untouched).
// No reference in the image.
float CmdLineParam::get_arg_float()
{
    return (float)atof(arg);
}

// 0x53e4d0  Confidence: exact. No reference in the image.
char *CmdLineParam::get_arg()
{
    return arg;
}

// 0x53e4e0  Confidence: exact. No reference in the image.
// The n-th argument (from 0) that no parameter claimed, or NULL.
char *cmdline_get_unclaimed_arg(int n)
{
    for (int i = 0; i < cmdline_num_args; i++) {
        if (!cmdline_args[i].is_done) {
            if (n == 0)
                return cmdline_args[i].arg;
            n--;
        }
    }
    return NULL;
}
#endif // RUST_FILES_RETIRED
