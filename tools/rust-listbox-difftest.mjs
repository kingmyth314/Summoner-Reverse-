// The differential test of the Rust port's listbox module (2026-12-21, round 13; src/rust/notes/listbox.md): the 56 forwarded
// functions of vsdk/unnamed_listbox_0x52ca60.cpp on random list box worlds: the C++ reference body against the Rust export, with
// stand-ins that log every call into other C++ and answer from a hash of the case and the call's place (the layout calls from the
// content). See src/rust/pathfinding/src/listbox/difftest.cpp. No game files. The design is tools/rust-ui_widgets-difftest.mjs's.
//
//   node tools/rust-listbox-difftest.mjs [--cases N (112000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change in function
// NAME (the table below; never in the source tree), and the test must report differences for that function. --mutate all runs every
// mutant in turn (11,200 cases each) and prints one line per mutant; exit code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/listbox/difftest_root.rs). The unit is compiled with
// RUST_LISTBOX (its bodies become cpp_<name>), the glue modern/rust_listbox.cpp for the Rust's shims; every symbol the glue object
// defines except the shims (listbox_cb_*) gets another name (llvm-objcopy --redefine-sym), so the test's own public names (the C++
// bodies) and vtables win. Game functions nothing here calls are generated as stubs (named by a first link). Needs CLANG_DIR
// (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/listbox-difftest. Exit code: the test's.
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
const out = join(repo, "build", "listbox-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNIT = join(src, "vsdk", "unnamed_listbox_0x52ca60.cpp");

// One deliberate change per tested function: [test name, signature text, text in its body, replacement]. Applied to the first
// match after the signature.
const MUTANTS = [
  ["e_wrap_text", "ui_listbox_entry::wrap_text(", "cur_indent = wrap_indent;", "cur_indent = indent;"],
  ["e_line_top", "ui_listbox_entry::line_top(", "* line + y;", "* line + y + 1;"],
  ["e_line_bottom", "ui_listbox_entry::line_bottom(", "* line + y + fh;", "* line + y + fh - 1;"],
  ["e_line_at_y_with_spacing", "ui_listbox_entry::line_at_y_with_spacing(", "line = num_lines - 1;", "line = num_lines;"],
  ["e_line_at_y", "ui_listbox_entry::line_at_y(", "if (line < 0)", "if (line < 1)"],
  ["layout_entry", "ui_listbox::layout_entry(", "int width = 999999;", "int width = 99;"],
  ["get_view_width", "ui_listbox::get_view_width(", "return w - margin * 2;", "return w - margin;"],
  ["is_entry_visible", "ui_listbox::is_entry_visible(", "if (get_view_height() + vscroll > e->y)", "if (get_view_height() + vscroll >= e->y)"],
  ["get_view_height", "ui_listbox::get_view_height(", "return h - v_margin * 2;", "return h - v_margin;"],
  ["is_entry_fully_visible", "ui_listbox::is_entry_fully_visible(", "if (vscroll > e->y)", "if (vscroll >= e->y)"],
  ["update_vscrollbar", "ui_listbox::update_vscrollbar(", "vscrollbar->set_range(get_content_height());", "vscrollbar->set_range(get_content_width());"],
  ["get_content_height", "ui_listbox::get_content_height(", "return content_height;", "return content_height + 1;"],
  ["update_hscrollbar", "ui_listbox::update_hscrollbar(", "hscrollbar->set_range(get_content_width());", "hscrollbar->set_range(get_content_height());"],
  ["get_content_width", "ui_listbox::get_content_width(", "return content_width;", "return content_width + 1;"],
  ["recalc_content_size", "ui_listbox::recalc_content_size(", "content_height -= entry_spacing;", "content_height -= entry_spacing + 1;"],
  ["entry_at", "ui_listbox::entry_at(", "return clamp ? entries.next : NULL;", "return clamp ? entries.prev : NULL;"],
  ["entry_above", "ui_listbox::entry_above(", "if (e->y > y)", "if (e->y >= y)"],
  ["entry_at_y", "ui_listbox::entry_at_y(", "if (e->height + e->y > y)", "if (e->height + e->y >= y)"],
  ["relayout_dirty", "ui_listbox::relayout_dirty(", "layout_entry(e, y - vscroll);", "layout_entry(e, y);"],
  ["sync_scrollbars", "ui_listbox::sync_scrollbars(", "scroll_line_down();\r\n            return;", "scroll_line_up();\r\n            return;"],
  ["scroll_right", "ui_listbox::scroll_right(", "set_hscroll(hscroll_step + hscroll);", "set_hscroll(hscroll_step + hscroll + 1);"],
  ["scroll_left", "ui_listbox::scroll_left(", "set_hscroll(hscroll - hscroll_step);", "set_hscroll(hscroll - hscroll_step - 1);"],
  ["set_hscroll", "ui_listbox::set_hscroll(", "if (pos < 0)", "if (pos < 1)"],
  ["scroll_line_down", "ui_listbox::scroll_line_down(", "set_vscroll(vscroll + 1, true);", "set_vscroll(vscroll + 2, true);"],
  ["scroll_line_up", "ui_listbox::scroll_line_up(", "set_vscroll(e->line_top(line), false);", "set_vscroll(e->line_top(line) - 1, false);"],
  ["set_vscroll", "ui_listbox::set_vscroll(", "if (!(flags & UI_LISTBOX_BY_PIXELS) || force) {", "if (!(flags & UI_LISTBOX_BY_PIXELS)) {"],
  ["process", "ui_listbox::process(", "if (typeahead_len > 0 && typeahead_timer.GetElapsedTime() > 1500)", "if (typeahead_len > 0 && typeahead_timer.GetElapsedTime() > 1400)"],
  ["process", "ui_listbox::process(", "if (tolower(t[i]) != typeahead[i])", "if (toupper(t[i]) != typeahead[i])"],
  ["process", "ui_listbox::process(", "send_event(UI_EVENT_LIST_DBLCLICK, UI_USE_ID);", "send_event(UI_EVENT_LIST_SELECT, UI_USE_ID);"],
  ["select_prev", "ui_listbox::select_prev(", "set_vscroll(selected->y, false);", "set_vscroll(selected->y, true);"],
  ["select_next", "ui_listbox::select_next(", "selected = selected->next;", "selected = selected->next->next;"],
  ["select_page_up", "ui_listbox::select_page_up(", "if (y < 0)", "if (y < 1)"],
  ["select_page_down", "ui_listbox::select_page_down(", "y = content_height - 1;", "y = content_height - 2;"],
  ["select_entry", "ui_listbox::select_entry(", "vscroll = selected->y;", "vscroll = selected->y + 1;"],
  ["dtor", "ui_listbox::dtor(", "selected = NULL;\r\n    ui_gadget::dtor();", "ui_gadget::dtor();"],
  ["te_ctor", "ui_listbox_text_entry::ui_listbox_text_entry()", "text = buffer;", "text = buffer + 1;"],
  ["e_ctor", "ui_listbox_entry::ui_listbox_entry()", "data = -1;", "data = -2;"],
  ["te_set_text", "ui_listbox_text_entry::set_text(", "if (strlen(s) >= 255)", "if (strlen(s) >= 254)"],
  ["e_line_at_y_or_none", "ui_listbox_entry::line_at_y_or_none(", "return -1;", "return -2;"],
  ["e_set_font", "ui_listbox_entry::set_font(", "this->font = font;", "this->font = font + 1;"],
  ["e_set_text", "ui_listbox_entry::set_text(", "text = (char *)s;", "text = (char *)s + 1;"],
  ["ctor", "ui_listbox::ui_listbox()", "flags = 0;", "flags = 1;"],
  ["create", "ui_listbox::create(", "hscroll_step = 10;", "hscroll_step = 11;"],
  ["get_selected", "ui_listbox::get_selected(", "return selected;", "return entries.next;"],
  ["select_by_data", "ui_listbox::select_by_data(", "return true;", "return false;"],
  ["select_by_text", "ui_listbox::select_by_text(", "select_entry(e, scroll_into_view);", "select_entry(e, true);"],
  ["find_by_text", "ui_listbox::find_by_text(", "trim_whitespace(trimmed, text, 256);", "strcpy(trimmed, text);"],
  ["clear_selection", "ui_listbox::clear_selection(", "selected = NULL;", "selected = entries.next;"],
  ["add_entry", "ui_listbox::add_entry(", "if (_stricmp(e->text, p->text) < 0) {", "if (_stricmp(e->text, p->text) > 0) {"],
  ["add_entry", "ui_listbox::add_entry(", "content_height = content_height - first->height - entry_spacing;", "content_height = content_height - first->height;"],
  ["remove_entry", "ui_listbox::remove_entry(", "vscroll = top->y;", "vscroll = top->y + 1;"],
  ["clear", "ui_listbox::clear(", "set_vscroll(0, false);", "set_vscroll(1, false);"],
  ["scroll_page_up", "ui_listbox::scroll_page_up(", "vscroll = top + fh;", "vscroll = top + fh + 1;"],
  ["scroll_page_up", "ui_listbox::scroll_page_up(", "vscroll = entry_at(0, vscroll, true)->y;", "vscroll = entry_at(0, vscroll, true)->y + 1;"],
  ["scroll_page_down", "ui_listbox::scroll_page_down(", "vscroll = e->line_at_y_or_none(vscroll) * fh + e->y;", "vscroll = e->line_at_y_or_none(vscroll) * fh + e->y + 1;"],
  ["snap_scroll_bottom", "ui_listbox::snap_scroll_bottom(", "return y - get_view_height();", "return y - get_view_height() + 1;"],
  ["snap_scroll_top", "ui_listbox::snap_scroll_top(", "return p->next->y;", "return p->next->y + 1;"],
  ["draw", "ui_listbox::draw(", "gr_string(x + 1, y + 1, line, e->font, gr_string_mode);", "gr_string(x + 2, y + 1, line, e->font, gr_string_mode);"],
  ["draw", "ui_listbox::draw(", "c = &e->colors[4];", "c = &e->colors[2];"],
  ["set_sorted", "ui_listbox::set_sorted(", "flags &= ~UI_LISTBOX_SORTED;", "flags &= ~UI_LISTBOX_WRAP;"],
  ["e_dtor", "ui_listbox_entry::~ui_listbox_entry()", "{\r\n}", "{\r\n    dirty = 7;\r\n}"],
];

function mutate(text, [fn, sig, from, to]) {
  const at0 = text.indexOf(sig);
  if (at0 < 0) throw new Error(`mutant ${fn}: signature "${sig}" not found`);
  const at = text.indexOf(from, at0);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the signature`);
  return text.slice(0, at) + to + text.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "liblistbox.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "listbox", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "listbox", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_LISTBOX"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_listbox.cpp"), join(out, "rust_listbox.o"), ["-DLISTBOX_DIFFTEST"]);
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ [A-Za-z] (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("listbox_cb_") && !n.startsWith(".")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "listbox", "difftest.cpp"), join(out, "difftest.o"));
const unitObj = compile(UNIT, join(out, "unit.o"));

function build(replaceObj, tag) {
  const objs = [replaceObj || unitObj, glueObj, testObj];
  const exe = join(out, `listbox-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => (s.startsWith("_Z") && !s.startsWith("_ZTV")) || /^(exp_|rg_|modern_)/.test(s)), data = stubs.filter((s) => !fns.includes(s));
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
  console.log(`built ${exe} (${stubs.length} stubs: ${stubs.join(" ").slice(0, 600)})`);
  if (args.includes("--no-run")) process.exit(0);
  const r = spawnSync(exe, [opt("--cases", "112000"), opt("--seed", "1")], { stdio: "inherit" });
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${[...new Set(MUTANTS.map((m) => m[0]))].join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, basename(UNIT));   // same name, so __FILE__-free units compile alike
  writeFileSync(file, mutate(readFileSync(UNIT, "latin1"), m), "latin1");
  const obj = compile(file, join(out, "mutant.o"));
  const { exe } = build(obj, "-mutant");
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "11200" : "112000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[0]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]} (${m[2].slice(0, 40)}): ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
