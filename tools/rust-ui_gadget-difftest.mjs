// The differential test of the Rust port's ui_gadget module (round 7, 2026-12-16; src/rust/notes/ui_gadget.md): the 66
// ported functions of the widget units (gadget, ui_button, ui_static, progress) on random widget worlds, the C++
// reference body against the Rust export, with stand-ins that log every call into other C++. See
// src/rust/pathfinding/src/ui_gadget/difftest.cpp. No game files.
//
//   node tools/rust-ui_gadget-difftest.mjs [--cases N (198000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate change in
// function NAME (the table below; never in the source tree), and the test must report differences for that function
// (it runs only that function's cases). --mutate all runs every mutant in turn and prints one line per mutant; exit
// code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/ui_gadget/difftest_root.rs). The four units are
// compiled with RUST_UI_GADGET (their bodies become <class>_ug_cpp::cpp_<name>), the glue modern/rust_ui_gadget.cpp with
// UI_GADGET_DIFFTEST (its public names run those bodies; its shims are the Rust's calls out), the real ui_element unit
// plain. Other game symbols are generated as stubs (named by a first link). Needs CLANG_DIR (llvm-mingw) and rustc with
// the x86_64-pc-windows-gnullvm target. Output: build/ui_gadget-difftest. Exit code: the test's (0 = no difference).
import { mkdirSync, existsSync, writeFileSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "ui_gadget-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNITS = {
  gadget: join(src, "vsdk", "unnamed_gadget_0x52bfe0.cpp"),
  button: join(src, "vsdk", "unnamed_ui_button_0x526940.cpp"),
  static: join(src, "vsdk", "unnamed_ui_static_0x527e20.cpp"),
  progress: join(src, "vsdk", "unnamed_progress_0x503dd0.cpp"),
};
// The function names in the order of the test's table (engine/rust/ui_gadget_rust.h).
const NAMES = ["unlink", "init", "identity", "find_nearest_up", "find_nearest_down", "find_nearest_left", "find_nearest_right",
  "send_event", "process", "dtor", "get_screen_x", "get_screen_y", "is_owned", "is_hidden", "is_shown", "is_disabled",
  "set_parent", "get_window", "get_first_child", "get_next_sibling", "set_focus", "clear_focus", "is_selected",
  "is_mouse_over", "get_type", "set_hotkey", "clear_hotkeys", "has_hotkey", "get_mask_pixel", "hit_test",
  "set_hotspot", "draw", "is_selectable", "set_disabled", "set_enabled", "clear_window_refs",
  "bitmap_link", "bitmap_clear", "bitmap_set", "bitmap_draw",
  "button_fire_click", "button_can_accept_drop", "button_process", "button_dtor", "button_create",
  "button_create_in_parent", "button_set_tooltip", "button_set_text", "button_was_clicked", "button_is_pressed",
  "button_get_flags", "button_get_text", "button_get_drag_origin", "button_press", "button_draw_arrow", "button_draw",
  "button_is_selectable",
  "static_dtor", "static_process", "static_create", "static_set_tooltip", "static_set_text", "static_get_text",
  "static_draw",
  "progress_set_callback", "progress_update"];

// One deliberate change per function: [test name, unit, C++ definition, text in its body, replacement] (the first
// match after the definition line). The "self-call made static" mutants replace a virtual call on this with the
// qualified base call (design: a virtual call on this must go through the vtable).
const MUTANTS = [
  ["unlink", "gadget", "ui_gadget::unlink", "next_sibling = NULL;", "next_sibling = next;"],
  ["init", "gadget", "ui_gadget::init", "hotspot = 0;", "hotspot = 1;"],
  ["identity", "gadget", "ui_gadget::identity", "return x;", "return x + 1;"],
  ["find_nearest_up", "gadget", "ui_gadget::find_nearest_up", "if (is_selectable()) {", "if (ui_gadget::is_selectable() || 1) {"],
  ["find_nearest_down", "gadget", "ui_gadget::find_nearest_down", "int dist = gy - y;", "int dist = gy - y + 1;"],
  ["find_nearest_left", "gadget", "ui_gadget::find_nearest_left", "miss = y - h - gy + 1;", "miss = y - h - gy;"],
  ["find_nearest_right", "gadget", "ui_gadget::find_nearest_right", "dist >= miss &&", "dist > miss &&"],
  ["send_event", "gadget", "ui_gadget::send_event", "value = id;", "value = id + 1;"],
  ["process", "gadget", "ui_gadget::process", "key = g->process(key);", "key = g->ui_gadget::process(key);"],
  ["dtor", "gadget", "ui_gadget::dtor", "window = NULL;", "owned = 0;"],
  ["get_screen_x", "gadget", "ui_gadget::get_screen_x", "return window->x + x + offset;", "return window->x + x;"],
  ["get_screen_y", "gadget", "ui_gadget::get_screen_y", "return parent->get_screen_y(0) + y + offset;", "return parent->get_screen_y(0) + y;"],
  ["is_owned", "gadget", "ui_gadget::is_owned", "return owned;", "return !owned;"],
  ["is_hidden", "gadget", "ui_gadget::is_hidden", "if (parent && parent->is_hidden())", "if (parent && parent->is_disabled())"],
  ["is_shown", "gadget", "ui_gadget::is_shown", "return false;", "return true;"],
  ["is_disabled", "gadget", "ui_gadget::is_disabled", "if (parent && parent->is_disabled())", "if (parent && parent->ui_gadget::is_disabled())"],
  ["set_parent", "gadget", "ui_gadget::set_parent", "parent->first_child = this;", "parent->first_child = this; next_sibling = NULL;"],
  ["get_window", "gadget", "ui_gadget::get_window", "return window;", "return (ui_element *)parent;"],
  ["get_first_child", "gadget", "ui_gadget::get_first_child", "return first_child;", "return next_sibling;"],
  ["get_next_sibling", "gadget", "ui_gadget::get_next_sibling", "return next_sibling;", "return first_child;"],
  ["set_focus", "gadget", "ui_gadget::set_focus", "send_event(3, UI_USE_ID);", "send_event(3, 0);"],
  ["clear_focus", "gadget", "ui_gadget::clear_focus", "send_event(4, UI_USE_ID);", "ui_gadget::send_event(4, UI_USE_ID);"],
  ["is_selected", "gadget", "ui_gadget::is_selected", "->selected == this", "->mouse_over == this"],
  ["is_mouse_over", "gadget", "ui_gadget::is_mouse_over", "->mouse_over == this", "->selected == this"],
  ["get_type", "gadget", "ui_gadget::get_type", "return gadget_type;", "return hotspot;"],
  ["set_hotkey", "gadget", "ui_gadget::set_hotkey", "hotkeys[slot] = key;", "hotkeys[0] = key;"],
  ["clear_hotkeys", "gadget", "ui_gadget::clear_hotkeys", "hotkeys[i] = -1;", "hotkeys[i] = 0;"],
  ["has_hotkey", "gadget", "ui_gadget::has_hotkey", "if (key > 0) {", "if (key >= 0) {"],
  ["get_mask_pixel", "gadget", "ui_gadget::get_mask_pixel", "return parent->get_mask_pixel(x, y);", "return parent->ui_gadget::get_mask_pixel(x, y);"],
  ["hit_test", "gadget", "ui_gadget::hit_test", "pixel = get_mask_pixel(x, y);", "pixel = ui_gadget::get_mask_pixel(x, y);"],
  ["set_hotspot", "gadget", "ui_gadget::set_hotspot", "hotspot = size;", "hotspot = size + 1;"],
  ["draw", "gadget", "ui_gadget::draw", "if (is_disabled())", "if (ui_gadget::is_disabled())"],
  ["is_selectable", "gadget", "ui_gadget::is_selectable", "return false;", "return true;"],
  ["set_disabled", "gadget", "ui_gadget::set_disabled", "if (is_disabled())", "if (!is_disabled())"],
  ["set_enabled", "gadget", "ui_gadget::set_enabled", "ui_element::set_enabled(enabled);", "ui_element::set_enabled(!enabled);"],
  ["clear_window_refs", "gadget", "ui_gadget::clear_window_refs", "->selected = NULL;", "->selected = this;"],
  ["bitmap_link", "gadget", "ui_state_bitmap::link", "next = n;", "next = other;"],
  ["bitmap_clear", "gadget", "ui_state_bitmap::clear", "state = 0;", "state = 2;"],
  ["bitmap_set", "gadget", "ui_state_bitmap::set", "this->bm = bm;", "this->bm = bm + 1;"],
  ["bitmap_draw", "gadget", "ui_state_bitmap::draw", "x = -u;", "x = u;"],
  ["button_fire_click", "button", "ui_button::fire_click", "state = 7;", "state = 6;"],
  ["button_can_accept_drop", "button", "ui_button::can_accept_drop", "d->drag_amount + count <= capacity", "d->drag_amount + count < capacity"],
  ["button_process", "button", "ui_button::process", "repeat_timer.SetTimeout(150);", "repeat_timer.SetTimeout(151);"],
  ["button_dtor", "button", "ui_button::dtor", "state_pressed.clear();", "state_drag.clear();"],
  ["button_create", "button", "ui_button::create", "drag_amount = 1;", "drag_amount = 2;"],
  ["button_create_in_parent", "button", "ui_button::create_in_parent", "flags | UI_BUTTON_REPEATS", "flags"],
  ["button_set_tooltip", "button", "ui_button::set_tooltip", "t->font = -1;", "t->font = 0;"],
  ["button_set_text", "button", "ui_button::set_text", "strcpy(this->text, text);", "strcpy(this->text, text); this->text[0] ^= 1;"],
  ["button_was_clicked", "button", "ui_button::was_clicked", "state == 6 || state == 8", "state == 6 || state == 9"],
  ["button_is_pressed", "button", "ui_button::is_pressed", "state == 1 ||", "state == 0 ||"],
  ["button_get_flags", "button", "ui_button::get_flags", "return flags;", "return state;"],
  ["button_get_text", "button", "ui_button::get_text", "return text;", "return text + 1;"],
  ["button_get_drag_origin", "button", "ui_button::get_drag_origin", "- press_y;", "- press_x;"],
  ["button_press", "button", "ui_button::press", "state = 1;", "state = 2;"],
  ["button_draw_arrow", "button", "ui_button::draw_arrow", "t += 2 * aw;", "t += 2 * aw + 1;"],
  ["button_draw", "button", "ui_button::draw", "c = colors + 10;", "c = colors + 9;"],
  ["button_is_selectable", "button", "ui_button::is_selectable", "return is_shown() && !is_disabled();", "return is_shown();"],
  ["static_dtor", "static", "ui_static::dtor", "state_disabled.clear();", "state_normal.set(1);"],
  ["static_process", "static", "ui_static::process", "send_event(0x12, UI_USE_ID);", "send_event(0x13, UI_USE_ID);"],
  ["static_create", "static", "ui_static::create", "v_justify = 1;", "v_justify = 0;"],
  ["static_set_tooltip", "static", "ui_static::set_tooltip", "t->delay = delay;", "t->delay = x;"],
  ["static_set_text", "static", "ui_static::set_text", "strcpy(this->text, text);", "strcpy(this->text, text + (text[0] != 0));"],
  ["static_get_text", "static", "ui_static::get_text", "return text;", "return text + 2;"],
  ["static_draw", "static", "ui_static::draw", "tx = w - tw + sx;", "tx = w - tw + sx + 1;"],
  ["progress_set_callback", "progress", "progress_set_callback", "progress_next_time = timer_get(1000) + 100;", "progress_next_time = timer_get(1000) + 101;"],
  ["progress_update", "progress", "progress_update", "progress_next_time = now + 100;", "progress_next_time = now + 99;"],
];

function mutate(text, [, , fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn.replace(/:/g, "\\:")}\\(`, "m").exec(t)
    ?? new RegExp(`^${fn.replace(/:/g, "\\:")}\\(`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libui_gadget.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ui_gadget", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "ui_gadget", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_UI_GADGET"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_ui_gadget.cpp"), join(out, "rust_ui_gadget.o"), ["-DUI_GADGET_DIFFTEST"]);
const elemObj = compile(join(src, "vsdk", "unnamed_ui_element_0x542cd0.cpp"), join(out, "ui_element.o"));
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "ui_gadget", "difftest.cpp"), join(out, "difftest.o"));
const unitObjs = {};
for (const [k, p] of Object.entries(UNITS)) unitObjs[k] = compile(p, join(out, `unit-${k}.o`));

function build(objs, tag) {
  const exe = join(out, `ui_gadget-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], { encoding: "latin1" });
  if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  const l = link([so]);
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return { exe, stubs };
}
const allObjs = (over = {}) => [...Object.keys(UNITS).map((k) => over[k] ?? unitObjs[k]), glueObj, elemObj, testObj];

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(allObjs(), "");
  console.log(`built ${exe} (${stubs.length} stubs${stubs.length ? ": " + stubs.join(" ") : ""})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "198000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, `mutant-${m[1]}.cpp`);
  writeFileSync(file, mutate(readFileSync(UNITS[m[1]], "latin1"), m), "latin1");
  // the mutant copy sits outside the source tree: its includes are by the -I paths only
  const obj = compile(file, join(out, `mutant-${m[1]}.o`));
  const { exe } = build(allObjs({ [m[1]]: obj }), `-mutant-${m[0]}`); // one exe per mutant (a just-written exe can stay locked by a scanner)
  const f = NAMES.indexOf(m[0]);
  const r = spawnSync(exe, [opt("--cases", "3000"), opt("--seed", "1"), String(f)], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[0]}\\s+(\\d+) calls (\\d+) differences`, "m").exec(r.stdout || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[2]} differences in ${row[1]} calls` : `no result (exit ${r.status})`} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
