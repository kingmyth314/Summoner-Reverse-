// The Rust port, round 13 (2026-12-21): the glue of the start-up device (src/rust/notes/startup.md): the constructors the
// Rust start-up functions (src/rust/pathfinding/src/startup.rs) run in place. Each is the class's own public constructor,
// so it reaches whatever owns that constructor (the Rust of console_saves and object_life, the pair under --rust-check), and
// the virtual tables stay the C++'s. Not original code; empty without the Rust modules.
#if defined(RUST_CONSOLE_SAVES) && defined(RUST_OBJECT_LIFE)
#include "vsdk/os/console.h"
#include "vsdk/os/cmdline.h"
#include "vsdk/ui/window.h"
// data_c (round 13, stage 2): the vtable classes of the groups party and scene (R13 helper_b/requests.md, data_c)
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/effects/fx.h"
#include "summoner/unnamed_cutscene_0x434900.h"

#include <new>

extern "C" {
void startup_c_console_command(void *p, const char *name, const char *help, void (*func)()) { new (p) console_command(name, help, func); }
void startup_c_cmdline_param(void *p, const char *name, const char *help, bool has_argument) { new (p) CmdLineParam(name, help, has_argument); }
void startup_c_ui_window(void *p) { new (p) ui_window; }
void startup_c_character(void *p) { new (p) Character; }
void startup_c_obj(void *p, int type) { new (p) obj(type); }
void startup_c_cutscene(void *p) { new (p) cutscene; }
void startup_c_effect_object(void *p) { new (p) effect_object; }
}
#endif
