// unnamed_ui_element_0x542cd0.cpp - Sum.exe v1.40, code 0x542cd0-0x54302c: ui_element, the common base of
// ui_window and ui_gadget (vsdk\ui in sum.symbols; vtable 0x581ea0). The file name is a placeholder: no path
// string, no strings.tbl block (docs/sum-exe/vsdk-ui.md: the vsdk\ui file names are not in the binary).
// Written from the Sum.exe disassembly (tools/asm.mjs). Target: VC++ 6.0 (cl 12.00.8966).
// Confidence per function: exact = expect identical code, likely = same semantics, small layout risk,
// unsure = the source shape is a guess.
//
// Unit range: after the float helper object (its last COMDATs 0x542cb0 / 0x542cc0) and before
// skeleton.cpp (vim_alloc 0x543040); ui_tooltip's compiler-generated scalar deleting destructor (0x543010)
// closes it. .data 0x5ac8dc (the automatic id counter; skeleton.cpp's "vim" follows at 0x5ac8e0), no .bss.
// The EH funclet of ~ui_element is 0x57d61e. 0x543030 (sum.symbols ui_stub_ret_543030, a bare ret with
// no reference) is written as skeleton.cpp's first function (D5609; NOTES decomp67).

#ifdef RUST_UI_WIDGETS
// The Rust port, round 7: the reference classes of the rename windows below (first: the final-class device).
#include "engine/rust/ui_widgets_rust.h"
#endif
#include "vsdk/ui/ui.h"

// The next automatic id (init with id < 0): -1, -2, ...; back to -1 should it ever turn positive (label ours).
#ifdef RUST_DATA_UI_AUTO   // data-to-rust
extern int ui_next_auto_id;
#else
int ui_next_auto_id = -1;                             // 0x5ac8dc
#endif   // data-to-rust

#ifndef RUST_UI_WIDGETS_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_UI_WIDGETS
#define ui_element ui_element_uw_cpp
#define dtor cpp_dtor
#endif
// 0x542cd0  vtable 0x581ea0 slot 0 (sum.symbols ui_element__free_tooltips). Confidence: exact (unit /Ob0, D8402; the
// unlink order). Frees every tooltip; the element counts as not initialised afterwards.
// 0x543010 ui_tooltip__scalar_deleting_dtor: the `delete t` helper (compiler-generated). Confidence: exact.
void ui_element::dtor()
{
#ifdef RUST_UI_WIDGETS
#undef ui_element
#undef dtor
#endif
    ui_tooltip *t;

    while ((t = tooltips.next) != &tooltips) {
        t->prev->next = t->next;
        t->next->prev = t->prev;
        t->next = NULL;
        t->prev = NULL;
        delete t;
    }
    initialized = 0;
}
#endif // RUST_UI_WIDGETS_RETIRED

#ifndef RUST_OBJECT_LIFE_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_OBJECT_LIFE
#include "engine/rust/object_life_ref.h"
OL_REF_CD(ui_element)
#define ui_element ui_element_ol_cpp
#endif
// 0x542d20  Confidence: exact.
ui_element::ui_element()
{
    initialized = 0;
    tooltips.prev = &tooltips;
    tooltips.next = &tooltips;
}

// 0x542d40  Confidence: exact (the EH frame destroys the tooltips sentinel, a ui_tooltip member, D4707).
ui_element::~ui_element()
{
    ui_element::dtor();
}
#ifdef RUST_OBJECT_LIFE
#undef ui_element
#endif
#endif // RUST_OBJECT_LIFE_RETIRED

#ifndef RUST_UI_WIDGETS_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_UI_WIDGETS
#define ui_element ui_element_uw_cpp
#define init cpp_init
#endif
// 0x542da0  Confidence: exact (the store order).
void ui_element::init(int kind, int x, int y, int w, int h, int id)
{
#ifdef RUST_UI_WIDGETS
#undef ui_element
#undef init
#endif
    if (id < 0) {
        id = ui_next_auto_id--;
        if (ui_next_auto_id > 0)
            ui_next_auto_id = -1;
    }
    name[0] = 0;
    this->kind = kind;
    this->x = x;
    this->y = y;
    this->w = w;
    callback = NULL;
    disabled = 0;
    hidden = 0;
    this->h = h;
    this->id = id;
    initialized = 1;
}

#ifdef RUST_UI_WIDGETS
#define ui_element ui_element_uw_cpp
#define get_kind cpp_get_kind
#endif
// 0x542e10  Confidence: exact.
int ui_element::get_kind()
{
#ifdef RUST_UI_WIDGETS
#undef ui_element
#undef get_kind
#endif
    return kind;
}

#ifdef RUST_UI_WIDGETS
#define ui_element ui_element_uw_cpp
#define set_position cpp_set_position
#endif
// 0x542e20  Confidence: exact. No caller found.
void ui_element::set_position(int x, int y)
{
#ifdef RUST_UI_WIDGETS
#undef ui_element
#undef set_position
#endif
    this->x = x;
    this->y = y;
}

#ifdef RUST_UI_WIDGETS
#define ui_element ui_element_uw_cpp
#define get_position cpp_get_position
#endif
// 0x542e40  Confidence: exact.
void ui_element::get_position(int *x, int *y)
{
#ifdef RUST_UI_WIDGETS
#undef ui_element
#undef get_position
#endif
    *x = this->x;
    *y = this->y;
}

#ifdef RUST_UI_WIDGETS
#define ui_element ui_element_uw_cpp
#define set_size cpp_set_size
#endif
// 0x542e60  Confidence: exact.
void ui_element::set_size(int w, int h)
{
#ifdef RUST_UI_WIDGETS
#undef ui_element
#undef set_size
#endif
    this->w = w;
    this->h = h;
}

#ifdef RUST_UI_WIDGETS
#define ui_element ui_element_uw_cpp
#define get_size cpp_get_size
#endif
// 0x542e80  Confidence: exact.
void ui_element::get_size(int *w, int *h)
{
#ifdef RUST_UI_WIDGETS
#undef ui_element
#undef get_size
#endif
    *w = this->w;
    *h = this->h;
}
#endif // RUST_UI_WIDGETS_RETIRED

#ifdef RUST_UI_WIDGETS
// The reference bodies of set_hidden .. set_enabled compare ui_current_gadget (ui_gadget *) with this
// (ui_element_uw_cpp *): seen as a ui_element * here (the same pointer, ui_element is the first base).
#define ui_current_gadget (*(ui_element **)&ui_current_gadget)
#endif
#ifndef RUST_UI_WIDGETS_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_UI_WIDGETS
#define ui_element ui_element_uw_cpp
#define set_hidden cpp_set_hidden
#endif
// 0x542ea0  Confidence: exact. Hiding the focused gadget takes the focus away first (event 4).
void ui_element::set_hidden(bool hide)
{
#ifdef RUST_UI_WIDGETS
#undef ui_element
#undef set_hidden
#endif
    hidden = hide;
    if (ui_current_gadget == this && hidden == true) {
        ui_current_gadget = NULL;
        send_event(4, UI_USE_ID);
    }
}

#ifdef RUST_UI_WIDGETS
#define ui_element ui_element_uw_cpp
#define set_visible cpp_set_visible
#endif
// 0x542ed0  Confidence: exact.
void ui_element::set_visible(bool show)
{
#ifdef RUST_UI_WIDGETS
#undef ui_element
#undef set_visible
#endif
    hidden = !show;
    if (ui_current_gadget == this && hidden == true) {
        ui_current_gadget = NULL;
        send_event(4, UI_USE_ID);
    }
}

#ifdef RUST_UI_WIDGETS
#define ui_element ui_element_uw_cpp
#define set_disabled cpp_set_disabled
#endif
// 0x542f10  vtable slot 2. Confidence: exact. Event 9 when disabled, 10 when enabled.
void ui_element::set_disabled(bool d)
{
#ifdef RUST_UI_WIDGETS
#undef ui_element
#undef set_disabled
#endif
    if (disabled == d)
        return;
    disabled = d;
    if (ui_current_gadget == this && disabled == true) {
        ui_current_gadget = NULL;
        send_event(4, UI_USE_ID);
    }
    if (disabled)
        send_event(9, UI_USE_ID);
    else
        send_event(10, UI_USE_ID);
}

#ifdef RUST_UI_WIDGETS
#define ui_element ui_element_uw_cpp
#define set_enabled cpp_set_enabled
#endif
// 0x542f70  vtable slot 3. Confidence: exact.
void ui_element::set_enabled(bool enabled)
{
#ifdef RUST_UI_WIDGETS
#undef ui_element
#undef set_enabled
#endif
    if (disabled != enabled)
        return;
    disabled = !enabled;
    if (ui_current_gadget == this && disabled == true) {
        ui_current_gadget = NULL;
        send_event(4, UI_USE_ID);
    }
    if (disabled)
        send_event(9, UI_USE_ID);
    else
        send_event(10, UI_USE_ID);
}
#endif // RUST_UI_WIDGETS_RETIRED

#ifdef RUST_UI_WIDGETS
#undef ui_current_gadget
#endif
#ifndef RUST_UI_WIDGETS_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_UI_WIDGETS
#define ui_element ui_element_uw_cpp
#define is_hidden cpp_is_hidden
#endif
// 0x542fe0  Confidence: exact.
bool ui_element::is_hidden()
{
#ifdef RUST_UI_WIDGETS
#undef ui_element
#undef is_hidden
#endif
    return hidden;
}

#ifdef RUST_UI_WIDGETS
#define ui_element ui_element_uw_cpp
#define is_shown cpp_is_shown
#endif
// 0x542ff0  Confidence: exact.
bool ui_element::is_shown()
{
#ifdef RUST_UI_WIDGETS
#undef ui_element
#undef is_shown
#endif
    return !hidden;
}

#ifdef RUST_UI_WIDGETS
#define ui_element ui_element_uw_cpp
#define is_disabled cpp_is_disabled
#endif
// 0x543000  vtable slot 4. Confidence: exact.
bool ui_element::is_disabled()
{
#ifdef RUST_UI_WIDGETS
#undef ui_element
#undef is_disabled
#endif
    return disabled;
}
#endif // RUST_UI_WIDGETS_RETIRED
