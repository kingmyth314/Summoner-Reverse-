// The Rust port, round 13 (2026-12-21): the glue of the start-up device (src/rust/notes/startup.md): the constructors the
// Rust start-up functions (src/rust/pathfinding/src/startup.rs) run in place. Each is the class's own public constructor,
// so it reaches whatever owns that constructor (the Rust of console_saves and object_life, the pair under --rust-check), and
// the virtual tables stay the C++'s. Not original code; empty without the Rust modules.
// Stage 2 (2026-12-21): the gadget classes (the script editor's 125 windows and gadgets, the load screen's), the allocation
// pool, and for data_a the conversation classes and StringPool(int).
#if defined(RUST_CONSOLE_SAVES) && defined(RUST_OBJECT_LIFE) && !defined(RUST_STARTUP_RETIRED)
#include "vsdk/os/console.h"
#include "vsdk/os/cmdline.h"
#include "vsdk/os/norlsallocpool.h"
#include "vsdk/os/stringpool.h"
#include "vsdk/ui/ui.h"
#include "vsdk/ui/ui_gadgets.h"
#include "vsdk/ui/ui_container.h"
#include "vsdk/ui/window.h"
#include "levelscripts/conversation.h"
// data_c (round 13, stage 2): the vtable classes of the groups party and scene (R13 helper_b/requests.md, data_c)
#include "engine/objects/objects.h"
#include "engine/objects/living_entity.h"
#include "engine/effects/fx.h"
#include "summoner/unnamed_cutscene_0x434900.h"

#include <new>

// The sizes the Rust start-up files declare the objects with (startup.rs, startup/script_editor.rs).
static_assert(sizeof(ui_window) == 0x568, "ui_window");
static_assert(sizeof(ui_button) == 0x498, "ui_button");
static_assert(sizeof(ui_inputbox) == 0x5f8, "ui_inputbox");
static_assert(sizeof(ui_container) == 0x3d0, "ui_container");
static_assert(sizeof(ui_listbox) == 0x390, "ui_listbox");
static_assert(sizeof(ui_static) == 0x420, "ui_static");
static_assert(sizeof(ui_checkbox) == 0x3e8 && sizeof(ui_radio_button) == 0x3e8, "ui_checkbox");
static_assert(sizeof(NoRlsAllocPool) == 0x30, "NoRlsAllocPool");

extern "C" {
void startup_c_console_command(void *p, const char *name, const char *help, void (*func)()) { new (p) console_command(name, help, func); }
void startup_c_cmdline_param(void *p, const char *name, const char *help, bool has_argument) { new (p) CmdLineParam(name, help, has_argument); }
void startup_c_ui_window(void *p) { new (p) ui_window; }
// The gadgets. ui_radio_button has no constructor of its own: the implicit one (the check box's, then its virtual table).
void startup_c_ui_button(void *p) { new (p) ui_button; }
void startup_c_ui_inputbox(void *p) { new (p) ui_inputbox; }
void startup_c_ui_container(void *p) { new (p) ui_container; }
void startup_c_ui_listbox(void *p) { new (p) ui_listbox; }
void startup_c_ui_static(void *p) { new (p) ui_static; }
void startup_c_ui_checkbox(void *p) { new (p) ui_checkbox; }
void startup_c_ui_radio_button(void *p) { new (p) ui_radio_button; }
void startup_c_norlsallocpool(void *p) { new (p) NoRlsAllocPool; }
// StringPool(int max_length) allocates its buffer at start-up, as the original does.
void startup_c_string_pool_size(void *p, int max_length) { new (p) StringPool(max_length); }
// The conversation classes (game/unnamed_dialogue_box_0x4d6660.cpp, the conversation units).
void startup_c_dialogue_box(void *p) { new (p) dialogue_box; }
void startup_c_dialogue_topic_list(void *p) { new (p) dialogue_topic_list; }
void startup_c_conversation(void *p) { new (p) conversation; }
void startup_c_conversation_controller(void *p) { new (p) conversation_controller; }
// For data_b and data_c (2026-12-21): a container, a character, an object list head (obj(type) links when type != 0), the cutscene,
// an effect object. An array element is built by one call each, in index order.
void startup_c_container(void *p) { new (p) container; }
void startup_c_character(void *p) { new (p) Character; }
void startup_c_item_obj(void *p) { new (p) item_obj; }   // round 15 (rs_startup_item_obj_pool, --retire objects)
void startup_c_obj(void *p, int type) { new (p) obj(type); }
void startup_c_cutscene(void *p) { new (p) cutscene; }
void startup_c_effect_object(void *p) { new (p) effect_object; }
}
#endif
