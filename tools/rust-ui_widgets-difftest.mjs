// The differential test of the Rust port's ui_widgets module (2026-12-16, round 7; src/rust/notes/ui_widgets.md): the
// 74 forwarded functions of the six widget units (ui_element, the UI manager, the slider unit, checkbox, input box,
// ui_container) and cb_line, on random widget worlds: the C++ reference body against the Rust export, with stand-ins
// that log every call into other C++ and answer from a hash of the case and the call's place. See
// src/rust/pathfinding/src/ui_widgets/difftest.cpp. No game files.
//
//   node tools/rust-ui_widgets-difftest.mjs [--cases N (150000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. One unit is copied into the build folder with one deliberate one-line change
// in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (15,000 cases each) and prints one line per mutant; exit code 0
// only if every mutant was caught. Mutants marked "self" make a virtual call on `this` static in the C++ (the design's
// "self-call made static" control): the Rust must make it through the vtable as the C++ does.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/ui_widgets/difftest_root.rs). The units are
// compiled with RUST_UI_WIDGETS (their bodies become cpp_<name>), the glue modern/rust_ui_widgets.cpp for the Rust's
// shims; every symbol the glue object defines except the shims (ui_widgets_cb_*) gets another name (llvm-objcopy
// --redefine-sym), so the test's own public names (the C++ bodies) and vtables win. Game functions nothing here calls
// are generated as stubs (named by a first link). Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/ui_widgets-difftest. Exit code: the test's (0 = no difference).
import { mkdirSync, existsSync, writeFileSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname, basename } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "ui_widgets-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const U = {
  el: join(src, "vsdk", "unnamed_ui_element_0x542cd0.cpp"),
  mg: join(src, "vsdk", "unnamed_ui_manager_0x52f570.cpp"),
  sl: join(src, "vsdk", "unnamed_ui_slider_0x55e040.cpp"),
  cb: join(src, "vsdk", "unnamed_checkbox_0x553ba0.cpp"),
  ib: join(src, "vsdk", "unnamed_inputbox_0x5521a0.cpp"),
  ct: join(src, "vsdk", "ui_container.cpp"),
};

// One deliberate change per tested function: [test name, unit, signature text, text in its body, replacement]. Applied
// to the first match after the signature.
const MUTANTS = [
  ["el_dtor", "el", "ui_element::dtor()", "initialized = 0;", "initialized = 2;"],
  ["el_init", "el", "ui_element::init(", "ui_next_auto_id = -1;", "ui_next_auto_id = -2;"],
  ["el_get_kind", "el", "ui_element::get_kind(", "return kind;", "return kind + 1;"],
  ["el_set_position", "el", "ui_element::set_position(", "this->y = y;", "this->y = x;"],
  ["el_get_position", "el", "ui_element::get_position(", "*y = this->y;", "*y = this->x;"],
  ["el_set_size", "el", "ui_element::set_size(", "this->h = h;", "this->h = w;"],
  ["el_get_size", "el", "ui_element::get_size(", "*h = this->h;", "*h = this->w;"],
  ["el_set_hidden", "el", "ui_element::set_hidden(", "send_event(4, UI_USE_ID);", "send_event(5, UI_USE_ID);"],
  ["el_set_visible", "el", "ui_element::set_visible(", "hidden = !show;", "hidden = show;"],
  ["el_set_disabled", "el", "ui_element::set_disabled(", "send_event(9, UI_USE_ID);", "((ui_gadget *)this)->ui_gadget::send_event(9, UI_USE_ID);", "self"],
  ["el_set_enabled", "el", "ui_element::set_enabled(", "send_event(10, UI_USE_ID);", "send_event(11, UI_USE_ID);"],
  ["el_is_hidden", "el", "ui_element::is_hidden(", "return hidden;", "return !hidden;"],
  ["el_is_shown", "el", "ui_element::is_shown(", "return !hidden;", "return hidden;"],
  ["el_is_disabled", "el", "ui_element::is_disabled(", "return disabled;", "return !disabled;"],
  ["atexit_nop", "mg", "void atexit_nop_52f710()", "{\r\n", "{\r\n    ui_group_depth++;\r\n"],
  ["play_sound", "mg", "void ui_play_sound(", "if (index <= 1)", "if (index <= 2)"],
  ["ui_init", "mg", "void ui_init()", "ui_slider_colors.c4.set(128, 128, 128, 255);", "ui_slider_colors.c4.set(128, 128, 127, 255);"],
  ["ui_draw", "mg", "void ui_draw(", "if (t->font == pixel)", "if (t->font != pixel)"],
  ["ui_process", "mg", "int ui_process(", "ui_tooltip_timer.SetTimeout(1000);", "ui_tooltip_timer.SetTimeout(999);"],
  // More for the two longest functions: the drop onto another button, the dragged button's text, the double clicks.
  ["ui_process", "mg", "int ui_process(", "ui_drag_gadget->send_event(0x11, UI_USE_ID);", "ui_drag_gadget->send_event(0x12, UI_USE_ID);"],
  ["ui_process", "mg", "int ui_process(", "ui_left_double_click_ok = !ui_left_double_clicked;", "ui_left_double_click_ok = ui_left_double_clicked;"],
  ["ui_draw", "mg", "void ui_draw(", "gr_string(x + 1, y + 1, text", "gr_string(x + 2, y + 1, text"],
  ["push_group", "mg", "void ui_push_group()", "ui_group_depth++;", "ui_group_depth += 2;"],
  ["pop_group", "mg", "void ui_pop_group()", "ui_group_depth--;", "ui_group_depth -= 2;"],
  ["ct_get_mask_buffer", "mg", "ui_container::get_mask_buffer()", "return mask_data;", "return mask_data + 1;"],
  ["win_get_mask_data", "mg", "ui_window::get_mask_data()", "return mask_data;", "return mask_data + 1;"],
  ["draw_bevel", "sl", "void ui_draw_bevel(", "y1 += inset;", "y1 += inset + 1;"],
  ["draw_raised", "sl", "void ui_draw_raised(", "&colors[0], &colors[1], width, 0);", "&colors[1], &colors[0], width, 0);"],
  ["g_fill_inset", "sl", "ui_gadget::fill_inset(", "w - inset * 2", "w - inset"],
  ["g_draw_bevel", "sl", "ui_gadget::draw_bevel(", "light, dark, width, inset);", "dark, light, width, inset);"],
  ["g_draw_raised", "sl", "ui_gadget::draw_raised(", "gr_set_color_ptr(&colors[2]);", "gr_set_color_ptr(&colors[1]);"],
  ["g_draw_sunken", "sl", "ui_gadget::draw_sunken(", "h - width * 2", "h - width"],
  ["sl_get_marker_rect", "sl", "ui_slider_base::get_marker_rect(", "*mw = marker_size;", "*mw = marker_size + 1;"],
  ["sl_process", "sl", "ui_slider_base::process(", "repeat_timer.SetTimeout(150);", "repeat_timer.SetTimeout(151);"],
  ["sl_create", "sl", "ui_slider_base::create(", "page_size = 1;", "page_size = 2;"],
  ["sl_set_tooltip", "sl", "ui_slider_base::set_tooltip(", "t->font = -1;", "t->font = -2;"],
  ["sl_get_pos", "sl", "ui_slider_base::get_pos(", "return pos;", "return pos + 1;"],
  ["sl_set_pos", "sl", "ui_slider_base::set_pos(", "pos = p;", "pos = p + 1;"],
  ["sl_set_marker_size", "sl", "ui_slider_base::set_marker_size(", "marker_size = size;", "marker_size = size + 1;"],
  ["sl_set_page_size", "sl", "ui_slider_base::set_page_size(", "page_size = size;", "page_size = size + 1;"],
  ["sl_draw", "sl", "ui_slider_base::draw(", "pos = count - 1;", "pos = count;"],
  ["sl_create_scrollbar", "sl", "ui_slider::create_scrollbar(", "count = lb->get_content_height() + (1 - view);", "count = lb->get_content_height() + (2 - view);"],
  ["sl_set_range", "sl", "ui_slider::set_range(", "count = content - visible + 1;", "count = content - visible;"],
  ["sl_update_marker", "sl", "ui_slider::update_marker(", "size = 7;", "size = 6;"],
  ["tt_draw", "sl", "ui_tooltip::draw(", "        px = 2;", "        px = 3;"],
  ["cb_process", "cb", "ui_checkbox::process(", "state = 2;", "state = 1;"],
  ["cb_dtor", "cb", "ui_checkbox::dtor(", "ui_gadget::dtor();", "ui_gadget::dtor(); state = 9;"],
  ["cb_create", "cb", "ui_checkbox::create(", "bm_pressed = -1;", "bm_pressed = -2;"],
  ["cb_set_tooltip", "cb", "ui_checkbox::set_tooltip(", "t->delay = delay;", "t->delay = delay + 1;"],
  ["cb_toggle", "cb", "ui_checkbox::toggle(", "checked = !checked;", "checked = true;"],
  ["cb_set_checked", "cb", "ui_checkbox::set_checked(", "this->checked = checked;", "this->checked = !checked;"],
  ["cb_is_checked", "cb", "ui_checkbox::is_checked(", "return checked;", "return !checked;"],
  ["cb_draw", "cb", "ui_checkbox::draw(", "if (colors[7].a) {", "if (colors[6].a) {"],
  ["cb_is_selectable", "cb", "ui_checkbox::is_selectable(", "return is_shown() && !is_disabled();", "return is_shown() || !is_disabled();"],
  ["rb_process", "cb", "ui_radio_button::process(", "if (g->get_type() == UI_TYPE_RADIO)", "if (g->get_type() == UI_TYPE_CHECKBOX)"],
  ["rb_create", "cb", "ui_radio_button::create(", "checked = true;", "checked = false;"],
  ["cb_line", "cb", "static inline void cb_line(", "gr_line(x0, y0, x1, y1, gr_line_mode);", "gr_line(x0, y0, x1, y0, gr_line_mode);"],
  ["ib_numpad_to_ascii", "ib", "ui_inputbox::numpad_to_ascii(", "case 0x48: return key_to_ascii(0x09);", "case 0x48: return key_to_ascii(0x0a);"],
  ["ib_is_char_allowed", "ib", "ui_inputbox::is_char_allowed(", "return char_filter(text, c);", "return !char_filter(text, c);"],
  ["ib_process", "ib", "ui_inputbox::process(", "text[strlen(text) - 1] = '\\0';", "text[0] = '\\0';"],
  ["ib_dtor", "ib", "ui_inputbox::dtor(", "ui_gadget::dtor();", "ui_gadget::dtor(); margin = 9;"],
  ["ib_create", "ib", "ui_inputbox::create(", "cursor_w = 2;", "cursor_w = 3;"],
  ["ib_set_tooltip", "ib", "ui_inputbox::set_tooltip(", "t->x = x;", "t->x = y;"],
  ["ib_set_valid_chars", "ib", "ui_inputbox::set_valid_chars(", "state = chars[i] == '-' ? 7 : 8;", "state = chars[i] == '-' ? 8 : 7;"],
  ["ib_set_invalid_chars", "ib", "ui_inputbox::set_invalid_chars(", "allowed['-'] = 1;\r\n                state = 0;", "state = 0;"],
  ["ib_set_text", "ib", "ui_inputbox::set_text(", "if (strlen(text) > (unsigned int)max_length)", "if (strlen(text) >= (unsigned int)max_length)"],
  ["ib_get_text", "ib", "ui_inputbox::get_text(", "return text;", "return text + 1;"],
  ["ib_draw", "ib", "ui_inputbox::draw(", "s = &buf[len - n + 2];", "s = &buf[len - n + 1];"],
  ["ib_is_selectable", "ib", "ui_inputbox::is_selectable(", "return is_shown() && !is_disabled();", "return is_shown();"],
  ["ct_process", "ct", "ui_container::process(", "if (is_hidden() || is_disabled())", "if (is_hidden())"],
  ["ct_dtor", "ct", "ui_container::dtor(", "mask_bm = -1;", "mask_bm = -2;"],
  ["ct_create", "ct", "ui_container::create(", "font = -1;", "font = -2;"],
  ["ct_set_tooltip", "ct", "ui_container::set_tooltip(", "t->font = font;", "t->font = font + 1;"],
  ["ct_set_label", "ct", "ui_container::set_label(", "strcpy(this->label, label);", "strcpy(this->label, label + (*label != 0));"],
  ["ct_load_mask_bitmap", "ct", "ui_container::load_mask_bitmap(", "if (bm < 0) {", "if (bm < 1) {"],
  ["ct_set_mask_bitmap", "ct", "ui_container::set_mask_bitmap(", "mask_bm = -1;\r\n    }", "mask_bm = -2;\r\n    }"],
  ["ct_get_mask_pixel", "ct", "ui_container::get_mask_pixel(", "return -1;", "return -2;"],
  ["ct_draw", "ct", "ui_container::draw(", "draw_bevel(&colors[0], &colors[1], 1, 1);", "draw_bevel(&colors[0], &colors[1], 1, 2);"],
];

function mutate(text, [fn, , sig, from, to]) {
  const at0 = text.indexOf(sig);
  if (at0 < 0) throw new Error(`mutant ${fn}: signature "${sig}" not found`);
  const at = text.indexOf(from, at0);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the signature`);
  return text.slice(0, at) + to + text.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libui_widgets.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ui_widgets", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "ui_widgets", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_UI_WIDGETS"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_ui_widgets.cpp"), join(out, "rust_ui_widgets.o"));
// Every symbol the glue defines except the shims (ui_widgets_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ [A-Za-z] (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("ui_widgets_cb_") && !n.startsWith(".")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "ui_widgets", "difftest.cpp"), join(out, "difftest.o"));
const unitObjs = Object.fromEntries(Object.entries(U).map(([k, f]) => [k, compile(f, join(out, `unit_${k}.o`))]));

function build(replace, tag) {
  const objs = [...Object.entries(unitObjs).map(([k, o]) => (replace && replace.k === k ? replace.obj : o)), glueObj, testObj];
  const exe = join(out, `ui_widgets-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => s.startsWith("_Z") || /^(exp_|rg_|modern_)/.test(s)), data = stubs.filter((s) => !fns.includes(s));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], { encoding: "latin1" });
  if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  const l = link([so]);
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return { exe, stubs };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(null, "");
  console.log(`built ${exe} (${stubs.length} stubs: ${stubs.join(" ").slice(0, 400)})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "150000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const unit = U[m[1]];
  const file = join(out, basename(unit));   // same name, so __FILE__-free units compile alike
  writeFileSync(file, mutate(readFileSync(unit, "latin1"), m), "latin1");
  const obj = compile(file, join(out, "mutant.o"));
  const { exe } = build({ k: m[1], obj }, "-mutant");
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "15000" : "150000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[0]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("ui_widgets difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}${m[5] ? " (self-call made static)" : ""}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
