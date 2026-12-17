// The differential test of the Rust port's dialogue module (2026-12-17, round 8; src/rust/notes/dialogue.md): the 57
// ported functions of game/unnamed_dialogue_box_0x4d6660.cpp (the conversation text box, the topic list and their
// records), game/new_dialogue.cpp (the panel, screen 13) and game/unnamed_dialogue_table_0x4feb50.cpp (the conversation
// records' members, parse_cflags and the parser's two helpers) on random states, the C++ reference body against the Rust
// export, with stand-ins that log every call into other C++ and answer from a hash of the case and the call's place. See
// src/rust/pathfinding/src/dialogue/difftest.cpp. No game files. Made from tools/rust-ui_screens-difftest.mjs (round 6).
//
//   node tools/rust-dialogue-difftest.mjs [--cases N (285000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit holding NAME is copied into the build folder with one deliberate
// one-line change in function NAME (the table below; never in the source tree), and the test must report differences
// for that function. --mutate all runs every mutant in turn (28,500 cases each) and prints one line per mutant; exit
// code 0 only if every mutant was caught. Two mutants are the step's rounding (box_draw, topic_draw: the f32 step of
// the 64-bit build before D28440).
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/dialogue/difftest_root.rs). The units are
// compiled with RUST_DIALOGUE (their bodies become cpp_<name>), the glue modern/rust_dialogue.cpp for the Rust's shims;
// every symbol the glue object defines other than the shims (dialogue_cb_*) is renamed (llvm-objcopy --redefine-sym),
// the vtables and type info included, so the test's own public names, which call the C++ bodies, win and the vtables
// are the test's. Game functions and data nothing here defines are generated as stubs (named by a first link). Image
// base 0x400000 and not large-address aware, as tools/link-build.mjs links the game (dialogue_line's text and
// dialogue_action's name / flag are 4-byte PTR32 fields). Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/dialogue-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "dialogue-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const harness = join(repo, "src", "rust", "pathfinding", "src", "dialogue");
const units = {
  box: join(src, "game", "unnamed_dialogue_box_0x4d6660.cpp"),
  panel: join(src, "game", "new_dialogue.cpp"),
  table: join(src, "game", "unnamed_dialogue_table_0x4feb50.cpp"),
};

// One deliberate change per tested function: [unit, test name, start of the definition line, text in its body,
// replacement]. Applied to the first match after the definition line.
const P = (n) => [`push_${n}`, `void conversation_topic::push_${n}(`, `r->next = ${n.endsWith("important") ? n : n + "s"};`, "r->next = 0;"];
const MUTANTS = [
  ["box", "split_quotes", "bool dialogue_line::split_quotes(", "lengths[*count] = q - p + 1;", "lengths[*count] = q - p;"],
  ["box", "box_layout", "void dialogue_box::layout()", "text_height += l->height;", "text_height += l->height + 1;"],
  ["box", "alloc_label", "dialogue_label *dialogue_box::alloc_label()", "if (!label[i].used)", "if (label[i].used)"],
  ["box", "free_label", "void dialogue_box::free_label(", "label[i].clear();", "label[i].used = 2;"],
  ["box", "topic_layout", "void dialogue_topic_list::layout()", "text_height += e->height;", "text_height += e->height + 1;"],
  ["box", "line_init", "void dialogue_line::init(", "height = gr_get_font_height(-1) * n;", "height = gr_get_font_height(-1) * (n + 1);"],
  ["box", "line_draw", "void dialogue_line::draw(", "x += w;", "x += w + 1;"],
  ["box", "entry_init", "void dialogue_topic_entry::init(", "this->state = state;", "this->state = state + 1;"],
  ["box", "entry_draw", "void dialogue_topic_entry::draw(", "gr_set_color_ptr(&dialogue_color_yellow);", "gr_set_color_ptr(&dialogue_color_gray);"],
  ["box", "base_reset", "void dialogue_box_base::reset()", "scroll_target = 0;", "scroll_target = 1;"],
  ["box", "set_rect", "void dialogue_box_base::set_rect(", "this->lines = lines;", "this->lines = lines + 1;"],
  ["box", "add_text", "dialogue_line *dialogue_box::add_text(", "if (spacer && count > 0) {", "if (spacer && count > 1) {"],
  ["box", "first_visible_line", "int dialogue_box::first_visible_line()", "> top_y)", ">= top_y)"],
  ["box", "last_visible_line", "int dialogue_box::last_visible_line()", "if (line[idx].top >= bottom)", "if (line[idx].top > bottom)"],
  ["box", "scroll_next_page", "void dialogue_box::scroll_next_page()", "scroll_target = min(scroll_target, 0);", "scroll_target = min(scroll_target, 1);"],
  ["box", "line_fits", "bool dialogue_box::line_fits(", "<= visible;", "< visible;"],
  ["box", "box_reset", "void dialogue_box::reset()", "label[i].clear();", "label[i].used = 1;"],
  ["box", "box_draw", "void dialogue_box::draw()", "double step = timer", "float step = timer"],
  ["box", "topic_add", "dialogue_topic_entry *dialogue_topic_list::add(", "if (count == DIALOGUE_RING) {", "if (count == DIALOGUE_RING - 1) {"],
  ["box", "item_visible", "bool dialogue_topic_list::item_visible(", "return bottom > 0 &&", "return bottom >= 0 &&"],
  ["box", "item_y", "int dialogue_topic_list::item_y(", "return (int)scroll + entry[item].top;", "return (int)scroll + entry[item].top + 1;"],
  ["box", "topic_reset", "void dialogue_topic_list::reset()", "dialogue_box_base::reset();", "dialogue_box_base::reset(); count = 1;"],
  ["box", "topic_draw", "void dialogue_topic_list::draw()", "double step = timer", "float step = timer"],
  ["box", "topic_box_reset", "void dialogue_topic_box_reset()", "dialogue_topic_box.reset();", "dialogue_topic_box.reset(); dialogue_topic_box.count = 2;"],
  ["box", "topic_box_add_kind3", "int dialogue_topic_box_add_kind3(", "dialogue_topic_box.add(topic, 3);", "dialogue_topic_box.add(topic, 4);"],
  ["box", "screen_open", "void dialogue_screen_open(", "interface_set_screen(13, &arg);", "interface_set_screen(12, &arg);"],
  ["box", "screen_close", "void dialogue_screen_close()", "interface_set_screen(0, 0);", "interface_set_screen(1, 0);"],
  ["box", "show_line", "void dialogue_show_line(", "add_text(text, kind, true, talker);", "add_text(text, kind, false, talker);"],
  ["panel", "load_bitmaps", "void dialogue_load_bitmaps()", "b->h = (int)(b->h * scale + 0.5f);", "b->h = (int)(b->h * scale + 0.75f);"],
  ["panel", "init", "void dialogue_init(", "dialogue_mode = 1;", "dialogue_mode = 2;"],
  ["panel", "leave", "void dialogue_leave()", "localize_strings[476]", "localize_strings[477]"],
  ["panel", "frame", "int dialogue_frame(", "dialogue_selected_topic = i;", "dialogue_selected_topic = i + 1;"],
  ["panel", "frame", "int dialogue_frame(", "&& last < dialogue_topic_box.count - 1) {", "&& last < dialogue_topic_box.count) {"],
  ["panel", "frame", "int dialogue_frame(", "scroll_target = -dialogue_topic_box.entry[first - 1].top;", "scroll_target = -dialogue_topic_box.entry[first].top;"],
  ["panel", "draw", "void dialogue_draw()", "(i == dialogue_selected_topic) ? 4 : 3;", "(i == dialogue_selected_topic) ? 3 : 4;"],
  ["panel", "mouse_in_panel", "bool dialogue_mouse_in_panel(", "dialogue_buttons[0].w, dialogue_buttons[0].h);", "dialogue_buttons[0].h, dialogue_buttons[0].w);"],
  ["table", "speaker_init", "void conversation_speaker::init(", "move_out_time = 1500;", "move_out_time = 1501;"],
  ["table", "find_topic", "conversation_topic *conversation_speaker::find_topic(", "return t;", "return t->next;"],
  ["table", "refresh_topic_flags", "void conversation_speaker::refresh_topic_flags()", "if (t == greeting || (bool)t->initial)", "if (t == greeting)"],
  ["table", "topic_init", "void conversation_topic::init(", "flags = 0;", "flags = 1;"],
  ["table", "add_topic", "void conversation_speaker::add_topic(", "topics_tail->next = topic;", "topics_tail->next = 0;"],
  ["table", "add_line", "void conversation_topic::add_line(", "lines_tail->next = line;", "lines_tail->next = 0;"],
  ...["add_topic", "remove_topic", "add_initial_topic", "remove_initial_topic", "hide_topic", "unhide_topic", "hide_quest",
      "unhide_quest", "set_important", "clear_important", "set_hail_topic"].map((n) => ["table", ...P(n)]),
  ["table", "parse_cflags", "int conversation::parse_cflags(", "flag = CFLAG_NO_ABORT;", "flag = CFLAG_IMPORTANT;"],
  ["table", "accept_line_kind", "DLG_INLINE bool dialogue_accept_line_kind(", "*kind = CLINE_FLECE;", "*kind = CLINE_JEKHAR;"],
  ["table", "accept_ref_kind", "DLG_INLINE bool dialogue_accept_ref_kind(", "*kind = 9;", "*kind = 8;"],
  ["table", "action_init", "void dialogue_action::init(", "this->species = species;", "this->species = -species;"],
  ["table", "line_rec_init", "void conversation_line::init(", "this->kind = kind;", "this->kind = kind + 1;"],
  ["table", "append_action", "void conversation_line::append_action(", "a->next = NULL;", "a->next = a;"],
];

function mutate(text, [, fn, def, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const at0 = t.split("\n").findIndex((l) => l.startsWith(def));
  if (at0 < 0) throw new Error(`mutant ${fn}: definition "${def}" not found`);
  const start = t.split("\n").slice(0, at0).join("\n").length;
  const at = t.indexOf(from, start);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libdialogue.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "dialogue", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, join(harness, "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_DIALOGUE"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_dialogue.cpp"), join(out, "rust_dialogue.o"));
// Every symbol the glue defines except the shims (dialogue_cb_*) gets another name: functions, vtables, type info.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", "--extern-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ [A-Z] (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("dialogue_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(harness, "difftest.cpp"), join(out, "difftest.o"));

// Not large-address aware, no high-entropy ASLR (as link-build.mjs patches the game's exe): everything below 4 GB.
function patchPe(exe) {
  const pe = readFileSync(exe), at = pe.readUInt32LE(0x3c);
  pe.writeUInt16LE(pe.readUInt16LE(at + 0x16) & ~0x20, at + 0x16);
  pe.writeUInt16LE(pe.readUInt16LE(at + 24 + 70) & ~0x20, at + 24 + 70);
  writeFileSync(exe, pe);
}

function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, f]) => compile(f, join(out, `unit-${k}${tag}.o`)));
  const objs = [...unitObjs, glueObj, testObj];
  const exe = join(out, `dialogue-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-Wl,--image-base,0x400000",
    "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => s.startsWith("_Z") || s === "exp_log"), data = stubs.filter((s) => !fns.includes(s));
  writeFileSync(join(out, `stubs${tag}.txt`), stubs.join("\n") + "\n");
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], { encoding: "latin1" });
  if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  let l = link([so]);
  for (let k = 0; l.status && /Permission denied/.test((l.stdout || "") + (l.stderr || "")) && k < 5; k++) l = link([so]);
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  patchPe(exe);
  return { exe, stubs };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(units, "");
  console.log(`built ${exe} (${stubs.length} stubs${args.includes("--stubs") ? `: ${stubs.join(" ")}` : ""})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "285000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[1] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[1]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, `mutant-${m[0]}.cpp`);
  writeFileSync(file, mutate(readFileSync(units[m[0]], "latin1"), m), "latin1");
  const { exe } = build({ ...units, [m[0]]: file }, "-mutant");
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "28500" : "285000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("dialogue difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
