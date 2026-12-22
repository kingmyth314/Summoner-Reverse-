// unnamed_listbox_0x52ca60.cpp - Sum.exe v1.40, code 0x52ca60-0x52f444 (vsdk\ui; the unit's file name is
// not in the binary, so the name is a placeholder). Written from the Sum.exe disassembly (tools/asm.mjs).
// Target: VC++ 6.0 (cl 12.00.8966), /O2. Confidence per function: exact = expect identical code,
// likely = same semantics, small layout or scheduling risk, unsure = the source shape is a guess.
//
// The list box gadget (ui_listbox, vtable 0x581e34) and its entries (ui_listbox_entry 0x581e30, the text
// entry ui_listbox_text_entry 0x581e2c): word wrapping, scrolling by pixels / lines / entries with the
// view aligned to the top or the bottom, keyboard and type-ahead selection, drawing.
//
// Unit bounds (NOTES.md): the .bss block 0x2cbf584-0x2cbf623 (the two line tables) follows window.cpp's
// literals (..0x2cbf583) and precedes the UI manager's (0x2cbf628); .data 0x5a95e4-0x5a9601 (one literal)
// follows window.cpp's (..0x5a95e3); the EH funclets of its three EH functions form one int3-padded block
// 0x57d510-0x57d556 after window.cpp's; the object ends with its compiler-generated COMDATs (the two
// scalar deleting destructors and the text entry's implicit destructor, 0x52f400-0x52f444). The start
// is not proven: the gadget base before it has no data and no EH.

#include <string.h>
#include <ctype.h>
#include <stdlib.h>
#include "vsdk/ui/ui_gadgets.h"
#include "vsdk/gr/gr.h"
#include "vsdk/gr/gr_font.h"
#include "vsdk/os/key.h"
#include "vsdk/os/plainstring.h"
#ifdef RUST_LISTBOX
#include "engine/rust/listbox_rust.h"   // the reference class of the rename windows (Rust port round 13)
#endif
#include "experimental/ui_shift.h"   // FIXED_BUILD only (widescreen); keep it the last include

// ---- .bss (0x2cbf584-0x2cbf623) -------------------------------------------------------------------
#ifdef RUST_DATA_UI_AUTO   // data-to-rust
extern char *ui_listbox_line_starts[20];
extern int ui_listbox_line_lengths[20];
#else
char *ui_listbox_line_starts[20];   // 0x2cbf584
int ui_listbox_line_lengths[20];    // 0x2cbf5d4
#endif   // data-to-rust

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox_entry ui_listbox_entry_lb_cpp
#define wrap_text cpp_wrap_text
#endif
// 0x52ca60  Confidence: likely (the line width store `lw += indent`, register use of the callback's
// first argument). Lays out the text in lines; the first line is indented by indent, the others by
// wrap_indent; width_cb, when set and non-zero, gives the width of the line at y. F6202: more than 20
// lines overrun the line tables.
int ui_listbox_entry::wrap_text(int width, int y, int (*width_cb)(int y, int line_h))
{
#ifdef RUST_LISTBOX
#undef ui_listbox_entry
#undef wrap_text
#endif
    int line_h = gr_get_font_height(font) + line_spacing;
    char *s = text;
    int cur_indent;
    int max_w;

    num_lines = 0;
    this->width = 0;
    cur_indent = indent;
    for (;;) {
        int split;
        int lw, lh;

        max_w = 0;
        if (width_cb)
            max_w = width_cb(y, line_h);
        if (max_w == 0)
            max_w = width;

        char *next = gr_font_fit_string(&split, s, max_w - cur_indent, font);
        ui_listbox_line_starts[num_lines] = s;
        if (split >= 0)
            ui_listbox_line_lengths[num_lines] = split;
        else
            ui_listbox_line_lengths[num_lines] = strlen(s);
        num_lines++;

        gr_get_string_size(&lw, &lh, s, split, font);
        lw += cur_indent;
        if (lw > this->width)
            this->width = lw;
        if (!next)
            break;
        cur_indent = wrap_indent;
        y += line_h;
        s = next;
    }
    height = num_lines * line_h - line_spacing;
    return num_lines;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox_entry ui_listbox_entry_lb_cpp
#define line_top cpp_line_top
#endif
// 0x52cb70  Confidence: exact.
int ui_listbox_entry::line_top(int line)
{
#ifdef RUST_LISTBOX
#undef ui_listbox_entry
#undef line_top
#endif
    return (gr_get_font_height(font) + line_spacing) * line + y;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox_entry ui_listbox_entry_lb_cpp
#define line_bottom cpp_line_bottom
#endif
// 0x52cba0  Confidence: exact (operand order of the final adds).
int ui_listbox_entry::line_bottom(int line)
{
#ifdef RUST_LISTBOX
#undef ui_listbox_entry
#undef line_bottom
#endif
    int fh = gr_get_font_height(font);
    return (line_spacing + fh) * line + y + fh;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox_entry ui_listbox_entry_lb_cpp
#define line_at_y_with_spacing cpp_line_at_y_with_spacing
#endif
// 0x52cbd0  Confidence: exact (operand order). The line under y, counting the spacing above a line
// as part of it.
int ui_listbox_entry::line_at_y_with_spacing(int y)
{
#ifdef RUST_LISTBOX
#undef ui_listbox_entry
#undef line_at_y_with_spacing
#endif
    int line = (line_spacing - this->y + y) / (gr_get_font_height(font) + line_spacing);
    if (line < 0)
        return 0;
    if (line >= num_lines)
        line = num_lines - 1;
    return line;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox_entry ui_listbox_entry_lb_cpp
#define line_at_y cpp_line_at_y
#endif
// 0x52cc20  Confidence: exact.
int ui_listbox_entry::line_at_y(int y)
{
#ifdef RUST_LISTBOX
#undef ui_listbox_entry
#undef line_at_y
#endif
    int line = (y - this->y) / (gr_get_font_height(font) + line_spacing);
    if (line < 0)
        return 0;
    if (line >= num_lines)
        line = num_lines - 1;
    return line;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define layout_entry cpp_layout_entry
#endif
// 0x52cc60  Confidence: exact (shape of the width choice). Wrapping lists wrap to max_content_w, or to
// the view width without one; the others never wrap.
int ui_listbox::layout_entry(ui_listbox_entry *e, int y)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef layout_entry
#endif
    int width = 999999;
    if (flags & UI_LISTBOX_WRAP) {
        width = max_content_w;
        if (width == 0)
            width = get_view_width();
    }
    return e->wrap_text(width, y, wrap_width_cb);
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define is_entry_visible cpp_is_entry_visible
#endif
// 0x52cca0  Confidence: exact.
bool ui_listbox::is_entry_visible(ui_listbox_entry *e)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef is_entry_visible
#endif
    if (vscroll >= e->height + e->y)
        return false;
    if (get_view_height() + vscroll > e->y)
        return true;
    return false;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define is_entry_fully_visible cpp_is_entry_fully_visible
#endif
// 0x52cce0  Confidence: exact.
bool ui_listbox::is_entry_fully_visible(ui_listbox_entry *e)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef is_entry_fully_visible
#endif
    if (vscroll > e->y)
        return false;
    if (get_view_height() + vscroll >= e->height + e->y)
        return true;
    return false;
}
#endif // RUST_LISTBOX_RETIRED

// 0x52cd20  Confidence: exact. No caller.
bool ui_listbox::is_entry_bottom_visible(ui_listbox_entry *e)
{
    if (get_view_height() + vscroll >= e->height + e->y)
        return true;
    return false;
}

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define update_vscrollbar cpp_update_vscrollbar
#endif
// 0x52cd50  Confidence: exact.
void ui_listbox::update_vscrollbar()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef update_vscrollbar
#endif
    if (vscrollbar)
        vscrollbar->set_range(get_content_height());
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define update_hscrollbar cpp_update_hscrollbar
#endif
// 0x52cd70  Confidence: exact.
void ui_listbox::update_hscrollbar()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef update_hscrollbar
#endif
    if (hscrollbar)
        hscrollbar->set_range(get_content_width());
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define recalc_content_size cpp_recalc_content_size
#endif
// 0x52cd90  Confidence: exact (VC6 byte match, match29; was likely) (a byte match under /Ox /Ow, D7502). F6203: an empty list
// ends with content_height = -entry_spacing.
void ui_listbox::recalc_content_size()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef recalc_content_size
#endif
    content_height = 0;
    content_width = 0;
    for (ui_listbox_entry *e = entries.next; e != &entries; e = e->next) {
        if (e->width > content_width)
            content_width = e->width;
        e->y = content_height;
        content_height = e->height + entry_spacing + content_height;
    }
    if (max_content_w && content_width > max_content_w)
        content_width = max_content_w;
    content_height -= entry_spacing;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define entry_at cpp_entry_at
#endif
// 0x52ce20  Confidence: exact. The entry under a content point; with clamp, a point above the first
// entry or in the spacing between entries gives the entry below it.
ui_listbox_entry *ui_listbox::entry_at(int x, int y, bool clamp)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef entry_at
#endif
    ui_listbox_entry *e;

    if (entries.next == &entries || x < 0 || x >= content_width || y >= content_height)
        return NULL;
    if (y < 0)
        return clamp ? entries.next : NULL;
    for (e = entries.next; e != &entries; e = e->next) {
        if ((y >= e->y || clamp) && y < e->height + e->y)
            return e;
    }
    return NULL;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define entry_above cpp_entry_above
#endif
// 0x52ce90  Confidence: exact. The entry before the first one starting below y (the head's prev, the
// last entry, when none does).
ui_listbox_entry *ui_listbox::entry_above(int y)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef entry_above
#endif
    ui_listbox_entry *e;

    if (entries.next == &entries)
        return NULL;
    if (y < 0)
        return NULL;
    for (e = entries.next; e != &entries; e = e->next) {
        if (e->y > y)
            break;
    }
    return e->prev;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define entry_at_y cpp_entry_at_y
#endif
// 0x52ced0  Confidence: exact. The first entry whose bottom is below y.
ui_listbox_entry *ui_listbox::entry_at_y(int y)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef entry_at_y
#endif
    ui_listbox_entry *e;

    if (entries.next != &entries && y < content_height) {
        for (e = entries.next; e != &entries; e = e->next) {
            if (e->height + e->y > y)
                return e;
        }
    }
    return NULL;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define relayout_dirty cpp_relayout_dirty
#endif
// 0x52cf10  Confidence: exact. F6201: dirty is never cleared, so a dirty entry is laid out again on every
// process and draw (and the sizes recomputed).
void ui_listbox::relayout_dirty()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef relayout_dirty
#endif
    bool changed = false;
    int y = 0;

    for (ui_listbox_entry *e = entries.next; e != &entries; e = e->next) {
        if (e->dirty) {
            layout_entry(e, y - vscroll);
            changed = true;
        }
        y += e->height;
    }
    if (changed) {
        recalc_content_size();
        update_vscrollbar();
        update_hscrollbar();
    }
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define sync_scrollbars cpp_sync_scrollbars
#endif
// 0x52cf70  Confidence: exact. The scroll bars' arrow buttons and markers into the scroll positions.
void ui_listbox::sync_scrollbars()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef sync_scrollbars
#endif
    if (hscrollbar) {
        if (hscrollbar->inc_button && hscrollbar->inc_button->was_clicked()) {
            scroll_right();
            return;
        }
        if (hscrollbar->dec_button && hscrollbar->dec_button->was_clicked()) {
            scroll_left();
            return;
        }
        if (hscroll != hscrollbar->get_pos()) {
            set_hscroll(hscrollbar->get_pos());
            hscrollbar->set_pos(hscroll);
        }
    }
    if (vscrollbar) {
        if (vscrollbar->inc_button && vscrollbar->inc_button->was_clicked()) {
            scroll_line_down();
            return;
        }
        if (vscrollbar->dec_button && vscrollbar->dec_button->was_clicked()) {
            scroll_line_up();
            return;
        }
        if (vscroll != vscrollbar->get_pos()) {
            set_vscroll(vscrollbar->get_pos(), false);
            vscrollbar->set_pos(vscroll);
        }
    }
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define process cpp_process
#endif
// 0x52d080  vtable slot 5. Confidence: likely (the `key = 0; return key;` of the arrow cases stores
// into the argument as the code does; the scroll bar visibility tests are written as the branches
// fall). Mouse selection (event 0x18, a second click on the selection 0x19), the arrow and page keys,
// the wheel, and type-ahead: typed characters select the first entry that starts with them
// (case-insensitively), forgotten after 1.5 s. A hidden list box plays sound 7 on a click or its hotkey.
// F6205: the clicked y is not corrected for v_margin. D22903: the hidden case leaves through the final
// return (124 -> 104); the binary still has a return of its own there and keeps key in EBP.
int ui_listbox::process(int key)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef process
#endif
    if (is_disabled())
        return key;

    relayout_dirty();
    if (vscrollbar) {
        if (content_height <= get_view_height())
            vscrollbar->set_hidden(true);
        else
            vscrollbar->set_visible(true);
    }
    if (hscrollbar) {
        if (content_width <= get_view_width())
            hscrollbar->set_hidden(true);
        else
            hscrollbar->set_visible(true);
    }

    if (is_hidden()) {
        if (ui_left_pressed && is_mouse_over())
            ui_play_sound(7);
        if (has_hotkey(key))
            ui_play_sound(7);
        goto out;       // D22903: the shared return (EBX takes the zero constant, as in the binary)
    }

    key = ui_gadget::process(key);
    sync_scrollbars();

    if (is_mouse_over() && ui_left_pressed) {
        if (!(flags & UI_LISTBOX_NO_SELECT)) {
            int mx = ui_mouse_x - get_screen_x(0);
            int my = ui_mouse_y - get_screen_y(0);
            if (mx >= margin && mx < w - margin && my >= v_margin && my < h - v_margin) {
                ui_listbox_entry *e = entry_at(0, vscroll + my, false);
                if (e) {
                    if (selected != e) {
                        selected = e;
                        send_event(UI_EVENT_LIST_SELECT, UI_USE_ID);
                    } else if (ui_left_double_clicked) {
                        send_event(UI_EVENT_LIST_DBLCLICK, UI_USE_ID);
                    }
                    user_selected = true;
                }
            }
        }
        set_focus();
    }

    if (typeahead_len > 0 && typeahead_timer.GetElapsedTime() > 1500)
        typeahead_len = 0;

    if (this == ui_current_gadget) {
        if (ui_mouse_wheel > 0)
            scroll_line_up();
        else if (ui_mouse_wheel < 0)
            scroll_line_down();

        if (key) {
            switch (key) {
            case KEY_UP:
                select_prev();
                key = 0;
                return key;
            case KEY_DOWN:
                select_next();
                key = 0;
                return key;
            case KEY_LEFT:
                scroll_left();
                key = 0;
                return key;
            case KEY_RIGHT:
                scroll_right();
                key = 0;
                return key;
            case KEY_PAGEUP:
                select_page_up();
                key = 0;
                return key;
            case KEY_PAGEDOWN:
                select_page_down();
                key = 0;
                return key;
            }

            if (key == KEY_BACKSPACE || key == KEY_ENTER) {
                typeahead_len = 0;
            } else if (typeahead_len < 0x20) {
                key &= ~KEY_SHIFTED;
                int c = key_to_ascii(key);
                if (c != 0xff) {
                    typeahead[typeahead_len] = (char)c;
                    typeahead_len++;
                    typeahead_timer.SetTimeout(0);
                }
            }

            if (typeahead_len) {
                for (ui_listbox_entry *e = entries.next; e != &entries; e = e->next) {
                    char *t = e->text;
                    int i;
                    for (i = 0; i < typeahead_len; i++) {
                        if (tolower(t[i]) != typeahead[i])
                            break;
                    }
                    if (i == typeahead_len) {
                        select_entry(e, true);
                        send_event(UI_EVENT_LIST_SELECT, UI_USE_ID);
                        break;
                    }
                }
            }
        }
    }
out:
    return key;
}
#endif // RUST_LISTBOX_RETIRED

#if defined(MODERN_BUILD) && !defined(RUST_LISTBOX_RETIRED)
// The entries have a virtual set_text but a non-virtual destructor, so clang warns on every delete of one
// (even through its exact type, the classes not being final). This deletes an entry as the type add_entry
// allocated it as: its destructor, then operator delete, as VC6's scalar deleting destructors do.
static void listbox_delete_entry(ui_listbox_entry *e, bool preallocated)
{
    if (preallocated)
        e->ui_listbox_entry::~ui_listbox_entry();
    else
        ((ui_listbox_text_entry *)e)->ui_listbox_text_entry::~ui_listbox_text_entry();
    ::operator delete(e);
}
#endif

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define dtor cpp_dtor
#endif
// 0x52d420  vtable slot 0 (ui_listbox__destroy). Confidence: exact (the head's prev as the temporary,
// as the code does). Every entry is deleted as a base entry (non-virtual destructor; operator delete
// does not need the size).
void ui_listbox::dtor()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef dtor
#endif
    while (entries.next != &entries) {
        entries.prev = entries.next;
        entries.next = entries.next->next;
#ifdef MODERN_BUILD
        // What the binary does, spelled out (a text entry's own destructor is the base one): deleting a
        // text entry through the non-virtual base destructor is undefined in C++.
        entries.prev->ui_listbox_entry::~ui_listbox_entry();
        ::operator delete(entries.prev);
#else
        delete entries.prev;
#endif
    }
    list_init(&entries);
    selected = NULL;
    ui_gadget::dtor();
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
void ui_listbox_text_entry_lb_cpp::cpp_ctor()
#else
// 0x52d480  Confidence: exact.
ui_listbox_text_entry::ui_listbox_text_entry()
#endif
{
    text = buffer;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox_text_entry ui_listbox_text_entry_lb_cpp
#define set_text cpp_set_text
#endif
// 0x52d4a0  vtable slot 0 of 0x581e2c. Confidence: exact (the two copies share one inline strcpy in
// the code; an if / else of two strcpy calls tail-merges to it). Does not set dirty.
void ui_listbox_text_entry::set_text(const char *s)
{
#ifdef RUST_LISTBOX
#undef ui_listbox_text_entry
#undef set_text
#endif
    if (strlen(s) >= 255)
        strcpy(buffer, "text too long for pc version");
    else
        strcpy(buffer, s);
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox_entry ui_listbox_entry_lb_cpp
#define line_at_y_or_none cpp_line_at_y_or_none
#endif
// 0x52d4f0  Confidence: exact.
int ui_listbox_entry::line_at_y_or_none(int y)
{
#ifdef RUST_LISTBOX
#undef ui_listbox_entry
#undef line_at_y_or_none
#endif
    if (y >= this->y && y < height + this->y)
        return (y - this->y) / (gr_get_font_height(font) + line_spacing);
    return -1;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
void ui_listbox_entry_lb_cpp::cpp_ctor()
#else
// 0x52d540  Confidence: exact (store order: dirty last). next / prev are not set.
ui_listbox_entry::ui_listbox_entry()
#endif
{
    indent = 0;
    wrap_indent = 0;
    line_spacing = 0;
    font = -1;
    data = -1;
    dirty = 0;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
void ui_listbox_entry_lb_cpp::cpp_dtor()
#else
// 0x52d560  Confidence: exact (the vtable store only).
ui_listbox_entry::~ui_listbox_entry()
#endif
{
}
#endif // RUST_LISTBOX_RETIRED

// 0x52d570  Confidence: exact.
void ui_listbox_entry::set_indent(int indent)
{
    dirty = 1;
    this->indent = indent;
}

// 0x52d580  Confidence: exact.
void ui_listbox_entry::set_wrap_indent(int indent)
{
    dirty = 1;
    wrap_indent = indent;
}

// 0x52d590  Confidence: exact.
void ui_listbox_entry::set_line_spacing(int spacing)
{
    dirty = 1;
    line_spacing = spacing;
}

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox_entry ui_listbox_entry_lb_cpp
#define set_font cpp_set_font
#endif
// 0x52d5a0  Confidence: exact.
void ui_listbox_entry::set_font(int font)
{
#ifdef RUST_LISTBOX
#undef ui_listbox_entry
#undef set_font
#endif
    dirty = 1;
    this->font = font;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox_entry ui_listbox_entry_lb_cpp
#define set_text cpp_set_text
#endif
// 0x52d5b0  vtable slot 0 of 0x581e30. Confidence: exact. Keeps the caller's pointer.
void ui_listbox_entry::set_text(const char *s)
{
#ifdef RUST_LISTBOX
#undef ui_listbox_entry
#undef set_text
#endif
    text = (char *)s;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
void ui_listbox_lb_cpp::cpp_ctor()
#else
// 0x52d5c0  Confidence: exact (the members' constructors: ui_gadget, typeahead_timer, entries; then
// the body, whose list_init the scheduler puts ahead of the vtable store, D14300).
ui_listbox::ui_listbox()
#endif
{
    list_init(&entries);
    flags = 0;
    vscrollbar = NULL;
    hscrollbar = NULL;
    selected = NULL;
    wrap_width_cb = NULL;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define create cpp_create
#endif
// 0x52d650  Confidence: exact (VC6 byte match, m-1020 w9; was likely) (store order). Scroll bars are created here for flags 2 / 4
// (ui_slider::create_scrollbar stores them in vscrollbar / hscrollbar).
void ui_listbox::create(ui_element *window, int x, int y, int w, int h, int content_w, int content_h,
                        int id, int flags, bool owned)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef create
#endif
    init(window, UI_TYPE_LISTBOX, x, y, w, h, id, owned);
    this->flags = flags;
    bm_background = -1;
    max_content_w = content_w;
    max_content_h = content_h;
    hscroll = 0;
    vscroll = 0;
    content_width = 0;
    content_height = 0;
    user_selected = false;
    margin = 2;
    v_margin = 2;
    entry_spacing = 2;
    hscroll_step = 10;
    colors = &ui_listbox_colors.g0.c0;
    typeahead_len = 0;
    typeahead_timer.SetTimeout(0);
    vscrollbar = NULL;
    hscrollbar = NULL;

    if (flags & UI_LISTBOX_VSCROLLBAR) {
        ui_slider *s = new ui_slider;
        s->create_scrollbar(this, false, 11, -1, 1, false);
        s->owned = true;
    }
    if (flags & UI_LISTBOX_HSCROLLBAR) {
        ui_slider *s = new ui_slider;
        s->create_scrollbar(this, true, 11, -1, 1, false);
        s->owned = true;
    }
}
#endif // RUST_LISTBOX_RETIRED

// 0x52d7e0  Confidence: exact (VC6 byte match, match29; was likely) (a byte match under /Ox /Ow, D7502). Replaces the first tooltip (F6206: the old node is
// unlinked but not deleted, as in ui_button::set_tooltip).
void ui_listbox::set_tooltip(const char *text, int x, int y, int delay)
{
    ui_tooltip *t = tooltips.next;
    if (t != (ui_tooltip *)&tooltips) {
        ui_tooltip *prev = t->prev;
        ui_tooltip *next = t->next;
        t->next = NULL;
        t->prev = NULL;
        prev->next = next;
        next->prev = prev;
    }

    t = new ui_tooltip;
    t->delay = delay;
    t->x = x;
    t->y = y;
    t->font = -1;
    t->owner = this;
    t->colors = &ui_tooltip_colors.c0;
    strcpy(t->text, text);
    ui_tooltip *last = tooltips.prev;
    tooltips.prev = t;
    t->next = (ui_tooltip *)&tooltips;
    t->prev = last;
    last->next = t;
}

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define get_selected cpp_get_selected
#endif
// 0x52d8a0  Confidence: exact.
ui_listbox_entry *ui_listbox::get_selected()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef get_selected
#endif
    return selected;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define select_by_data cpp_select_by_data
#endif
// 0x52d8b0  Confidence: exact.
bool ui_listbox::select_by_data(int data, bool scroll_into_view)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef select_by_data
#endif
    for (ui_listbox_entry *e = entries.next; e != &entries; e = e->next) {
        if (e->data == data) {
            select_entry(e, scroll_into_view);
            return true;
        }
    }
    return false;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define select_by_text cpp_select_by_text
#endif
// 0x52d8f0  Confidence: exact.
bool ui_listbox::select_by_text(const char *text, bool scroll_into_view)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef select_by_text
#endif
    ui_listbox_entry *e = find_by_text(text);
    if (!e)
        return false;
    select_entry(e, scroll_into_view);
    return true;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define select_entry cpp_select_entry
#endif
// 0x52d920  Confidence: exact. Scrolls so the entry is at the top (at the bottom with
// UI_LISTBOX_ALIGN_BOTTOM) when it is not fully visible.
void ui_listbox::select_entry(ui_listbox_entry *e, bool scroll_into_view)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef select_entry
#endif
    selected = e;
    if (scroll_into_view && !is_entry_fully_visible(e)) {
        if (flags & UI_LISTBOX_ALIGN_BOTTOM)
            vscroll = selected->height + selected->y - get_view_height();
        else
            vscroll = selected->y;
        if (vscrollbar)
            vscrollbar->set_pos(vscroll);
    }
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define clear_selection cpp_clear_selection
#endif
// 0x52d9a0  Confidence: exact.
void ui_listbox::clear_selection()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef clear_selection
#endif
    selected = NULL;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define find_by_text cpp_find_by_text
#endif
// 0x52d9b0  Confidence: exact (strcmp is the inline intrinsic).
ui_listbox_entry *ui_listbox::find_by_text(const char *text)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef find_by_text
#endif
    char trimmed[256];

    trim_whitespace(trimmed, text, 256);
    for (ui_listbox_entry *e = entries.next; e != &entries; e = e->next) {
        if (!strcmp(e->text, trimmed))
            return e;
    }
    return NULL;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define add_entry cpp_add_entry
#endif
// 0x52da40  Confidence: exact (VC6 byte match, D21700: font stored before indent; the trim loop as a
// do / while with the test in the body; the sorted insert inside the search loop). With max_content_h, the
// oldest entries are dropped while the content is too high.
ui_listbox_entry *ui_listbox::add_entry(const char *text, int font, int indent, int wrap_indent,
                                        int line_spacing)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef add_entry
#endif
    ui_listbox_entry *e;
    ui_listbox_entry *first;

    if (flags & UI_LISTBOX_PREALLOCATED)
        e = new ui_listbox_entry;
    else
        e = new ui_listbox_text_entry;

    e->set_text(text);
    e->font = font;
    e->indent = indent;
    e->wrap_indent = wrap_indent;
    e->colors = &ui_listbox_entry_colors.g0.c0;
    e->line_spacing = line_spacing;
    layout_entry(e, -vscroll);

    first = entries.next;
    if (first == &entries) {
        e->y = 0;
        content_height = e->height;
    } else {
        if (max_content_h > 0) {
            content_height = e->height + entry_spacing + content_height;
            // D21700: a do / while keeps the height test at the loop top (a while is rotated).
            do {
                if (content_height > max_content_h) {
                    content_height = content_height - first->height - entry_spacing;
                    remove_entry(first);
                    first = entries.next;
                } else
                    break;
            } while (first != &entries);
        }
        if (flags & UI_LISTBOX_SORTED) {
            ui_listbox_entry *p;
            for (p = entries.next; p != &entries; p = p->next) {
                if (_stricmp(e->text, p->text) < 0) {
                    if (p) {   // D21700: the insert inside the loop
                        ui_listbox_entry *prev = p->prev;
                        p->prev = e;
                        e->prev = prev;
                        prev->next = e;
                        e->next = p;
                        goto inserted;
                    }
                    break;
                }
            }
        }
    }
    list_append(&entries, e);   // the binary's store order (D14301)

inserted:
    recalc_content_size();
    update_vscrollbar();
    update_hscrollbar();
    if (flags & UI_LISTBOX_ALIGN_BOTTOM)
        vscroll = e->height + e->y - get_view_height();
    return e;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define clear cpp_clear
#endif
// 0x52dc30  Confidence: exact (the unlink with temporaries in the code's store order).
void ui_listbox::clear()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef clear
#endif
    ui_listbox_entry *e;

    while ((e = entries.next) != &entries) {
        ui_listbox_entry *prev = e->prev;
        ui_listbox_entry *next = e->next;
        e->next = NULL;
        e->prev = NULL;
        prev->next = next;
        next->prev = prev;
#ifdef MODERN_BUILD
        listbox_delete_entry(e, (flags & UI_LISTBOX_PREALLOCATED) != 0);
#else
        if (flags & UI_LISTBOX_PREALLOCATED)
            delete e;
        else
            delete (ui_listbox_text_entry *)e;
#endif
    }
    selected = NULL;
    content_height = 0;
    content_width = 0;
    set_hscroll(0);
    set_vscroll(0, false);
    update_vscrollbar();
    update_hscrollbar();
}
#endif // RUST_LISTBOX_RETIRED

// 0x52dcc0  Confidence: exact. No caller.
bool ui_listbox::remove_by_text(const char *text)
{
    if (text && strlen(text)) {
        ui_listbox_entry *e = find_by_text(text);
        if (e) {
            remove_entry(e);
            return true;
        }
    }
    return false;
}

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define remove_entry cpp_remove_entry
#endif
// 0x52dd00  Confidence: exact (unlink store order). Keeps the view on the entry that was at the top.
// F6207: the new scroll position is not passed to the scroll bar, so the next process (sync_scrollbars)
// can move the view back to the scroll bar's old position.
void ui_listbox::remove_entry(ui_listbox_entry *e)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef remove_entry
#endif
    ui_listbox_entry *prev = e->prev;
    ui_listbox_entry *next = e->next;
    ui_listbox_entry *top;

    e->next = NULL;
    e->prev = NULL;
    prev->next = next;
    next->prev = prev;
#ifdef MODERN_BUILD
    listbox_delete_entry(e, (flags & UI_LISTBOX_PREALLOCATED) != 0);
#else
    if (flags & UI_LISTBOX_PREALLOCATED)
        delete e;
    else
        delete (ui_listbox_text_entry *)e;
#endif

    if (selected == e)
        selected = NULL;
    recalc_content_size();
    update_vscrollbar();
    update_hscrollbar();

    if (vscroll > content_height)
        top = entries.prev;
    else
        top = entry_at(0, vscroll, true);
    if (top) {
        if (flags & UI_LISTBOX_ALIGN_BOTTOM)
            vscroll = top->height + top->y - get_view_height();
        else
            vscroll = top->y;
    } else {
        vscroll = 0;
    }
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define select_prev cpp_select_prev
#endif
// 0x52dde0  Confidence: exact.
void ui_listbox::select_prev()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef select_prev
#endif
    if (entries.next == &entries)
        return;
    if (flags & UI_LISTBOX_NO_SELECT) {
        scroll_line_up();
        return;
    }
    if (selected == entries.next)
        return;

    if (selected == NULL) {
        if (flags & UI_LISTBOX_ALIGN_BOTTOM)
            selected = entry_at(0, get_view_height() + vscroll - 1, true);
        else
            selected = entry_at(0, vscroll, true);
    } else {
        selected = selected->prev;
    }
    if (selected && !is_entry_fully_visible(selected))
        set_vscroll(selected->y, false);
    send_event(UI_EVENT_LIST_SELECT, UI_USE_ID);
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define select_next cpp_select_next
#endif
// 0x52deb0  Confidence: exact.
void ui_listbox::select_next()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef select_next
#endif
    if (entries.next == &entries)
        return;
    if (flags & UI_LISTBOX_NO_SELECT) {
        scroll_line_down();
        return;
    }
    if (selected == entries.prev)
        return;

    if (selected == NULL) {
        if (flags & UI_LISTBOX_ALIGN_BOTTOM)
            selected = entry_at(0, get_view_height() + vscroll - 1, true);
        else
            selected = entry_at(0, vscroll, true);
    } else {
        selected = selected->next;
    }
    if (selected && !is_entry_fully_visible(selected))
        set_vscroll(selected->height + selected->y - get_view_height(), false);
    send_event(UI_EVENT_LIST_SELECT, UI_USE_ID);
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define scroll_left cpp_scroll_left
#endif
// 0x52df90  Confidence: exact.
void ui_listbox::scroll_left()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef scroll_left
#endif
    set_hscroll(hscroll - hscroll_step);
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define scroll_right cpp_scroll_right
#endif
// 0x52dfb0  Confidence: exact.
void ui_listbox::scroll_right()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef scroll_right
#endif
    set_hscroll(hscroll_step + hscroll);
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define select_page_up cpp_select_page_up
#endif
// 0x52dfd0  Confidence: exact.
void ui_listbox::select_page_up()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef select_page_up
#endif
    if (entries.next == &entries)
        return;
    if (selected) {
        if (is_entry_visible(selected))
            scroll_page_up();

        int y = selected->y - get_view_height();
        if (y < 0)
            y = 0;
        ui_listbox_entry *e = entry_at(0, y, true);
        if (selected != e) {
            selected = e;
            send_event(UI_EVENT_LIST_SELECT, UI_USE_ID);
        }
        user_selected = true;
    } else {
        scroll_page_up();
    }
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define select_page_down cpp_select_page_down
#endif
// 0x52e050  Confidence: exact (the `if (next)` test of a ring pointer). F6208: when the selected entry
// is the last one and taller than the view, next is the ring head, which becomes the selection.
void ui_listbox::select_page_down()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef select_page_down
#endif
    if (entries.next == &entries)
        return;
    if (selected) {
        if (is_entry_visible(selected))
            scroll_page_down();

        ui_listbox_entry *e = selected;
        if (e->height > get_view_height()) {
            e = e->next;
            if (e) {
                selected = e;
                send_event(UI_EVENT_LIST_SELECT, UI_USE_ID);
            }
        } else {
            int y = get_view_height() + selected->y;
            if (y > content_height - 1)
                y = content_height - 1;
            e = entry_at(0, y, true);
            if (selected != e) {
                selected = e;
                send_event(UI_EVENT_LIST_SELECT, UI_USE_ID);
            }
        }
        user_selected = true;
    } else {
        scroll_page_down();
    }
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define scroll_line_up cpp_scroll_line_up
#endif
// 0x52e110  Confidence: exact. One line (or one entry) up; bottom-aligned lists
// move the view's bottom edge.
void ui_listbox::scroll_line_up()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef scroll_line_up
#endif
    ui_listbox_entry *e;

    if (entries.next == &entries)
        return;
    if (is_entry_fully_visible(entries.next))
        return;

    if (flags & UI_LISTBOX_ALIGN_BOTTOM) {
        e = entry_at_y(get_view_height() + vscroll - 1);
        if (!e) {
            e = entries.prev;
            set_vscroll(e->height + e->y - get_view_height(), false);
            return;
        }
        if (flags & UI_LISTBOX_BY_ENTRY) {
            if (e == entries.next)
                return;
            e = e->prev;
            set_vscroll(e->height + e->y - get_view_height(), false);
            return;
        }
        int line = e->line_at_y_with_spacing(get_view_height() + vscroll - 1);
        if (line == 0) {
            if (e == entries.next)
                return;
            e = e->prev;
            set_vscroll(e->height + e->y - get_view_height(), false);
            return;
        }
        set_vscroll(e->line_bottom(line - 1) - get_view_height(), false);
        return;
    }

    e = entry_above(vscroll - 1);
    if (!e) {
        set_vscroll(entries.next->y, false);
        return;
    }
    if (flags & UI_LISTBOX_BY_ENTRY) {
        set_vscroll(e->y, false);
        return;
    }
    int line = e->line_at_y(vscroll - 1);
    set_vscroll(e->line_top(line), false);
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define scroll_line_down cpp_scroll_line_down
#endif
// 0x52e290  Confidence: exact. Top-aligned lists step one pixel and let set_vscroll snap.
void ui_listbox::scroll_line_down()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef scroll_line_down
#endif
    ui_listbox_entry *e;

    if (entries.next == &entries)
        return;
    if (is_entry_fully_visible(entries.prev))
        return;

    if (flags & UI_LISTBOX_ALIGN_BOTTOM) {
        e = entry_at_y(get_view_height() + vscroll);
        if (!e) {
            e = entries.prev;
            set_vscroll(e->height + e->y - get_view_height(), false);
            return;
        }
        if (flags & UI_LISTBOX_BY_ENTRY) {
            set_vscroll(e->height + e->y - get_view_height(), false);
            return;
        }
        int line = e->line_at_y_with_spacing(get_view_height() + vscroll);
        set_vscroll(e->line_bottom(line) - get_view_height(), false);
        return;
    }
    set_vscroll(vscroll + 1, true);
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define scroll_page_up cpp_scroll_page_up
#endif
// 0x52e380  Confidence: likely (the `if (vscroll != top)` shape that stores top on both paths; D22901:
// `top + fh` for the next line, 32 -> 20; left: the line snap's ECX / EDX and the binary's (line + 1) * fh).
// One view height up, then snapped to an entry (BY_ENTRY) or a line. Moves vscroll directly (no scroll
// bar update).
void ui_listbox::scroll_page_up()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef scroll_page_up
#endif
    ui_listbox_entry *e;
    int fh;

    user_selected = false;
    if (entries.next == &entries)
        return;

    vscroll -= get_view_height();
    if (flags & UI_LISTBOX_ALIGN_BOTTOM) {
        e = entries.next;
        if (e != NULL && vscroll < e->height - get_view_height())
            vscroll = e->height - get_view_height();
    } else if (vscroll < 0) {
        vscroll = 0;
    }

    if (!(flags & UI_LISTBOX_BY_ENTRY)) {
        if (flags & UI_LISTBOX_ALIGN_BOTTOM) {
            e = entry_at(0, get_view_height() + vscroll - 1, true);
            fh = gr_get_font_height(e->font);
            if (get_view_height() + vscroll - 1 <= e->y) {
                vscroll = e->y + fh - get_view_height();
            } else {
                int line = e->line_at_y_or_none(get_view_height() + vscroll - 1);
                vscroll = (line + 1) * fh + e->y - get_view_height();
            }
        } else {
            e = entry_at(0, vscroll, true);
            fh = gr_get_font_height(e->font);
            if (vscroll <= e->y) {
                vscroll = e->y;
            } else {
                int line = e->line_at_y_or_none(vscroll);
                int top = line * fh + e->y;
                if (vscroll == top)
                    vscroll = top;
                else if (line == e->num_lines - 1)
                    vscroll = e->next->y;
                else
                    vscroll = top + fh;     // D22901: the next line's top
            }
        }
    } else {
        if (flags & UI_LISTBOX_ALIGN_BOTTOM) {
            e = entry_at(0, get_view_height() + vscroll - 1, true);
            vscroll = e->height + e->y - get_view_height();
        } else {
            vscroll = entry_at(0, vscroll, true)->y;
        }
    }
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define scroll_page_down cpp_scroll_page_down
#endif
// 0x52e590  Confidence: exact (VC6 byte match, m-1020 w9; was likely). The inverse of scroll_page_up; does nothing when the view is already
// past the end. In BY_ENTRY mode an entry taller than the view is stepped over as a whole.
void ui_listbox::scroll_page_down()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef scroll_page_down
#endif
    ui_listbox_entry *e;
    ui_listbox_entry *last;
    int fh;

    if (entries.next == &entries)
        return;
    if (vscroll > content_height - get_view_height())
        return;
    user_selected = false;

    if (!(flags & UI_LISTBOX_BY_ENTRY)) {
        vscroll += get_view_height();
        if (flags & UI_LISTBOX_ALIGN_BOTTOM) {
            last = entries.prev;
            if (vscroll > last->y + last->height - get_view_height())
                vscroll = last->y + last->height - get_view_height();
            e = entry_at(0, get_view_height() + vscroll - 1, true);
            fh = gr_get_font_height(e->font);
            if (vscroll <= e->y) {
                vscroll = e->y + fh - get_view_height();
            } else {
                int line = e->line_at_y_or_none(get_view_height() + vscroll - 1);
                vscroll = (line + 1) * fh + e->y - get_view_height();
            }
        } else {
            if (vscroll >= content_height)
                vscroll = content_height - 1;
            e = entry_at(0, vscroll, true);
            fh = gr_get_font_height(e->font);
            if (vscroll <= e->y)
                vscroll = e->y;
            else
                vscroll = e->line_at_y_or_none(vscroll) * fh + e->y;
        }
    } else {
        if (flags & UI_LISTBOX_ALIGN_BOTTOM) {
            e = entry_at(0, get_view_height() + vscroll - 1, true);
            if (e->height > get_view_height() && e != entries.prev) {
                e = e->next;
                vscroll = e->height + e->y - get_view_height();
            } else {
                vscroll += get_view_height();
                last = entries.prev;
                if (vscroll > last->y + last->height - get_view_height())
                    vscroll = last->y + last->height - get_view_height();
                e = entry_at(0, get_view_height() + vscroll - 1, true);
                vscroll = e->height + e->y - get_view_height();
            }
        } else {
            e = entry_at(0, vscroll, true);
            if (e->height > get_view_height() && e != entries.prev) {
                vscroll = e->next->y;
                return;
            }
            vscroll += get_view_height();
            if (vscroll >= content_height)
                vscroll = content_height - 1;
            vscroll = entry_at(0, vscroll, true)->y;
        }
    }
}
#endif // RUST_LISTBOX_RETIRED

// 0x52e870  Confidence: exact. No caller.
void ui_listbox::scroll_page_right()
{
    hscroll += get_view_width();
    if (hscroll > content_width - get_view_width())
        hscroll = content_width - get_view_width();
}

// 0x52e8c0  Confidence: exact. No caller.
void ui_listbox::scroll_page_left()
{
    hscroll -= get_view_width();
    if (hscroll < 0)
        hscroll = 0;
}

// 0x52e8f0  Confidence: exact (the view width is fetched before hscroll is loaded). No caller.
float ui_listbox::get_hscroll_fraction()
{
    int range = content_width - get_view_width();

    return (float)hscroll / range;
}

// 0x52e920  Confidence: exact (VC6 byte match, m-1020b w13: lo through a float temporary assigned after
// last is read, the font height in a local; D13700). No caller. The scroll position between the first and
// the last stop. F6209: the line stops use the font height without line_spacing.
float ui_listbox::get_vscroll_fraction()
{
    float lo, hi;
    ui_listbox_entry *first = entries.next;
    ui_listbox_entry *last;

    if (first == &entries) {
        hi = 0.0f;
        lo = 0;
    } else if (flags & UI_LISTBOX_ALIGN_BOTTOM) {
        float t;
        if (!(flags & UI_LISTBOX_BY_ENTRY))
            t = (float)(gr_get_font_height(first->font) - get_view_height());
        else
            t = (float)(first->height - get_view_height());
        last = entries.prev;
        lo = t;
        hi = (float)(last->height + last->y - get_view_height());
    } else {
        last = entries.prev;
        lo = 0;
        if (!(flags & UI_LISTBOX_BY_ENTRY)) {
            int fh = gr_get_font_height(last->font);
            hi = (float)((last->num_lines - 1) * fh + last->y);
        } else {
            hi = (float)last->y;
        }
    }
    return (vscroll - lo) / (hi - lo);
}

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define set_hscroll cpp_set_hscroll
#endif
// 0x52ea00  Confidence: exact.
void ui_listbox::set_hscroll(int pos)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef set_hscroll
#endif
    if (pos > content_width - get_view_width())
        pos = content_width - get_view_width();
    if (pos < 0)
        pos = 0;
    hscroll = pos;
    if (hscrollbar)
        hscrollbar->set_pos(pos);
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define set_vscroll cpp_set_vscroll
#endif
// 0x52ea50  Confidence: exact. Clamped to the content, then snapped to an entry or line edge unless the
// list scrolls by pixels (force snaps anyway). Bottom-aligned lists shorter than the view get a negative
// position (the second clamp), which keeps their entries at the bottom.
void ui_listbox::set_vscroll(int pos, bool force)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef set_vscroll
#endif
    if (pos > content_height - get_view_height())
        pos = content_height - get_view_height();
    if (pos < 0)
        pos = 0;
    if ((flags & UI_LISTBOX_ALIGN_BOTTOM) && pos > content_height - get_view_height())
        pos = content_height - get_view_height();

    if (!(flags & UI_LISTBOX_BY_PIXELS) || force) {
        if (flags & UI_LISTBOX_ALIGN_BOTTOM)
            pos = snap_scroll_bottom(pos);
        else
            pos = snap_scroll_top(pos);
    }
    if (flags & UI_LISTBOX_BY_PIXELS) {
        if (pos > content_height - get_view_height())
            pos = content_height - get_view_height();
        if (pos < 0)
            pos = 0;
    }
    vscroll = pos;
    if (vscrollbar)
        vscrollbar->set_pos(pos);
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define snap_scroll_top cpp_snap_scroll_top
#endif
// 0x52eb20  Confidence: exact (VC6 byte match, match29; was likely) (loop shapes). The top of the first line (or entry) at or below y.
int ui_listbox::snap_scroll_top(int y)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef snap_scroll_top
#endif
    int result = y;
    ui_listbox_entry *e;

    if (entries.next == &entries)
        return y;

    for (e = entries.next; e != &entries; e = e->next) {
        if (e->y >= y)
            break;
    }
    if (e == &entries)
        return entries.prev->y;
    if (flags & UI_LISTBOX_BY_ENTRY)
        return e->y;
    if (e == entries.next)
        return e->y;

    ui_listbox_entry *p = e->prev;
    int fh = gr_get_font_height(p->font);
    int n = p->num_lines;
    int i = 0;
    if (n > 0) {
        int line_h = p->line_spacing + fh;
        int top = p->y;
        while (1) {
            result = top;
            if (top >= y)
                break;
            i++;
            top += line_h;
            if (i >= n)
                break;
        }
    }
    if (i == n)
        return p->next->y;
    return result;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define snap_scroll_bottom cpp_snap_scroll_bottom
#endif
// 0x52ebe0  Confidence: likely (register choice left, D21701; the argument slot reused for the result). The bottom of
// the last line (or entry) that ends at or above y + the view height, minus the view height. F6210:
// at the very end of the content the search stops at the ring head and reads its uninitialised
// num_lines / y.
int ui_listbox::snap_scroll_bottom(int y)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef snap_scroll_bottom
#endif
    ui_listbox_entry *e;

    if (entries.next == &entries)
        return y;

    int bottom = get_view_height() + y;
    ui_listbox_entry *first = entries.next;
    for (e = first; e != &entries; e = e->next) {
        if (e->height + e->y > bottom)
            break;
    }

    // D21701: the binary's block shape (the by-entry return of the first entry shares the final tail; the
    // font height before the view height; the line loop as a do / while with the bottom test first).
    if (e == first) {
        if (!(flags & UI_LISTBOX_BY_ENTRY)) {
            int fh = gr_get_font_height(e->font);
            return e->y + fh - get_view_height();
        }
    } else {
        if (flags & UI_LISTBOX_BY_ENTRY) {
            e = e->prev;
            return e->height + e->y - get_view_height();
        }
        int fh = gr_get_font_height(e->font);
        int i = 0;
        if (e->num_lines > 0) {
            int line_h = e->line_spacing + fh;
            int line_bottom = e->y + fh;
            do {
                if (line_bottom > bottom)
                    break;
                y = line_bottom;
                i++;
                line_bottom += line_h;
            } while (i < e->num_lines);
        }
        if (i == 0)
            e = e->prev;
        else
            return y - get_view_height();
    }
    return e->height + e->y - get_view_height();
}
#endif // RUST_LISTBOX_RETIRED

// 0x52ed00  Confidence: exact. No caller; the second argument is not read; no scroll bar update.
void ui_listbox::set_hscroll_fraction(float f, bool unused)
{
    if (f < 0.0f)
        f = 0.0f;
    else if (f > 1.0f)
        f = 1.0f;
    int range = content_width - get_view_width();
    if (range < 0)
        range = 0;
    hscroll = (int)(range * f);
}

// 0x52ed70  Confidence: likely (float rounding expression, branch order; D18903: the line search written
// with i * fh + top, distance 26 -> 16; the binary keeps top in EBP and num_lines in memory). No caller;
// the second argument is not read. The fraction between the first and the last stop, rounded, then snapped as
// scroll_page_* do (with the font height only, F6209).
void ui_listbox::set_vscroll_fraction(float f, bool unused)
{
    ui_listbox_entry *e;
    ui_listbox_entry *last;
    int lo, hi;
    int fh;

    if (f < 0.0f)
        f = 0.0f;
    else if (f > 1.0f)
        f = 1.0f;

    e = entries.next;
    user_selected = false;
    if (e == &entries) {
        lo = 0;
        hi = 0;
    } else if (flags & UI_LISTBOX_ALIGN_BOTTOM) {
        if (!(flags & UI_LISTBOX_BY_ENTRY))
            lo = gr_get_font_height(e->font) - get_view_height();
        else
            lo = e->height - get_view_height();
        last = entries.prev;
        hi = last->height + last->y - get_view_height();
    } else {
        last = entries.prev;
        lo = 0;
        if (!(flags & UI_LISTBOX_BY_ENTRY))
        {
            fh = gr_get_font_height(last->font);
            hi = (last->num_lines - 1) * fh + last->y;
        }
        else
            hi = last->y;
    }

    float v = (hi - lo) * f + lo;
    if (v >= 0.0f)
        vscroll = (int)(v + 0.5f);
    else
        vscroll = (int)(v - 0.5f);

    if (flags & UI_LISTBOX_ALIGN_BOTTOM) {
        e = entry_at(0, get_view_height() + vscroll - 1, true);
        if (!(flags & UI_LISTBOX_BY_ENTRY)) {
            if (vscroll <= e->y - get_view_height()) {
                e = e->prev;
                vscroll = e->height + e->y - get_view_height();
            } else {
                int line = e->line_at_y_or_none(get_view_height() + vscroll - 1);
                fh = gr_get_font_height(e->font);
                vscroll = (line + 1) * fh + e->y - get_view_height();
            }
        } else {
            vscroll = e->height + e->y - get_view_height();
        }
    } else if (f < 1.0f) {
        e = entry_at(0, vscroll, true);
        if (!(flags & UI_LISTBOX_BY_ENTRY)) {
            fh = gr_get_font_height(e->font);
            int top = e->y;
            if (vscroll <= top) {
                vscroll = top;
            } else {
                int i;
                for (i = 0; i < e->num_lines; i++) {
                    if (vscroll >= i * fh + top && vscroll < (i + 1) * fh + top)
                        break;
                }
                vscroll = i * fh + top;
            }
        } else {
            vscroll = e->y;
        }
    }
}

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define get_view_width cpp_get_view_width
#endif
// 0x52f020  Confidence: exact.
int ui_listbox::get_view_width()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef get_view_width
#endif
    return w - margin * 2;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define get_view_height cpp_get_view_height
#endif
// 0x52f030  Confidence: exact.
int ui_listbox::get_view_height()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef get_view_height
#endif
    return h - v_margin * 2;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define get_content_width cpp_get_content_width
#endif
// 0x52f040  Confidence: exact.
int ui_listbox::get_content_width()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef get_content_width
#endif
    return content_width;
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define get_content_height cpp_get_content_height
#endif
// 0x52f050  Confidence: exact.
int ui_listbox::get_content_height()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef get_content_height
#endif
    return content_height;
}
#endif // RUST_LISTBOX_RETIRED

// 0x52f060  Confidence: exact. No caller.
bool ui_listbox::is_empty()
{
    if (entries.next == &entries)
        return true;
    return false;
}

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define draw cpp_draw
#endif
// 0x52f080  vtable slot 7. Confidence: likely (local layout; the background branch's argument
// evaluation). Background bitmap or sunken frame, then each visible entry line by line, clipped to the
// view; the selection, the mouse-over entry (UI_LISTBOX_MOUSEOVER) and the hidden state use other
// colour pairs (text, shadow). A disabled list box is not drawn at all.
void ui_listbox::draw()
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef draw
#endif
    char line[512];
    ui_listbox_entry *hover;
    ui_listbox_entry *e;

    if (is_disabled())
        return;

    relayout_dirty();
    if (hscrollbar) {
        if (content_width > get_view_width())
            hscrollbar->set_visible(true);
        else
            hscrollbar->set_hidden(true);
    }
    if (vscrollbar) {
        if (content_height > get_view_height())
            vscrollbar->set_visible(true);
        else
            vscrollbar->set_hidden(true);
    }

    gr::reset_clip();
    if (!(flags & UI_LISTBOX_NO_BACKGROUND)) {
        if (bm_background >= 0) {
            gr_set_color(255, 255, 255, 255);
            gr_bitmap(bm_background, get_screen_x(0), get_screen_y(0), gr_bitmap_wrap_mode);
        } else if (is_hidden()) {   // D22902: one call per colour pair (the binary's `push 1` before the test)
            draw_sunken(&colors[3], 1);
        } else {
            draw_sunken(colors, 1);
        }
    }

    hover = NULL;
    if (flags & UI_LISTBOX_MOUSEOVER)
        hover = entry_at(hscroll + ui_mouse_x - get_screen_x(0), vscroll + ui_mouse_y - get_screen_y(0),
                         false);

    gr::set_clip(get_screen_x(0) + margin, get_screen_y(0) + v_margin, w - margin * 2,
                 h - v_margin * 2);

    for (e = entries.next; e != &entries; e = e->next) {
        if (!is_entry_visible(e))
            continue;

        int fh = gr_get_font_height(e->font);
        Color *c;
        if (is_hidden())
            c = &colors[6];
        else if (e == selected)
            c = &e->colors[2];
        else if ((flags & UI_LISTBOX_MOUSEOVER) && hover == e)
            c = &e->colors[4];
        else
            c = e->colors;

        int y = e->y - vscroll;
        int lines = layout_entry(e, y);
        for (int i = 0; i < lines; i++) {
            int x = (i ? e->wrap_indent : e->indent) - hscroll;
            if ((y >= 0 && fh + y <= get_view_height()) || (flags & UI_LISTBOX_BY_PIXELS)) {
                strncpy(line, ui_listbox_line_starts[i], ui_listbox_line_lengths[i]);
                line[ui_listbox_line_lengths[i]] = '\0';
                if (c[1].a) {
                    gr_set_color_ptr(&c[1]);
                    gr_string(x + 1, y + 1, line, e->font, gr_string_mode);
                }
                gr_set_color_ptr(c);
                gr_string(x, y, line, e->font, gr_string_mode);
            }
            y += e->line_spacing + fh;
        }
    }
    ui_gadget::draw();
}
#endif // RUST_LISTBOX_RETIRED

#ifndef RUST_LISTBOX_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_LISTBOX
#define ui_listbox ui_listbox_lb_cpp
#define set_sorted cpp_set_sorted
#endif
// 0x52f3d0  Confidence: exact (`== true` gives the cmp al, 1).
void ui_listbox::set_sorted(bool sorted)
{
#ifdef RUST_LISTBOX
#undef ui_listbox
#undef set_sorted
#endif
    if (sorted == true)
        flags |= UI_LISTBOX_SORTED;
    else
        flags &= ~UI_LISTBOX_SORTED;
}
#endif // RUST_LISTBOX_RETIRED

// 0x52f400  ui_listbox_entry::`scalar deleting destructor' (from `delete e`). Compiler-generated.
// 0x52f420  ui_listbox_text_entry::`scalar deleting destructor' (from `delete (ui_listbox_text_entry *)e`).
//           Compiler-generated.
// 0x52f440  ui_listbox_text_entry::~ui_listbox_text_entry, implicit (jmp ~ui_listbox_entry).
//           Compiler-generated.
