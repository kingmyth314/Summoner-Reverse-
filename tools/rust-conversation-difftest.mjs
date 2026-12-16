// The differential test of the Rust port's conversation module (2026-12-15, round 5; src/rust/notes/conversation.md):
// all 51 ported functions of the conversation units (game/conversation.cpp, game/conversationctl.cpp) on random fake
// worlds, the C++ reference body against the Rust export, with mocks that log every call into other C++. See
// src/rust/pathfinding/src/conversation/difftest.cpp. No game files.
//
//   node tools/rust-conversation-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change
// in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (3,000 cases of that function each) and prints one line per
// mutant; exit code 0 only if every mutant was caught.
//
// Built as tools/rust-cutscene-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/conversation/difftest_root.rs); the two units with RUST_CONVERSATION (their bodies become
// cpp_<name>, the members the window classes' cpp_<name>); the glue modern/rust_conversation.cpp for the Rust's
// shims, its other functions renamed (llvm-objcopy --redefine-sym) so the test's public names, which call the C++
// bodies, win; game functions and data nothing here defines generated as stubs (named by a first link). Needs
// CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/conversation-difftest.
// Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "conversation-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNITS = { db: join(src, "game", "conversation.cpp"), ctl: join(src, "game", "conversationctl.cpp") };

// One deliberate change per function: [unit, definition name, text in its body, replacement, the test's report name,
// the test's function index]. Applied to the first match after the function's definition line.
const MUTANTS = [
  ["db", "conversation::alloc_storage", "level = -1;\n    return 0;", "level = -2;\n    return 0;", "conversation::alloc_storage"],
  ["db", "conversation::clear", "name_count = 0;", "name_count = 1;", "conversation::clear"],
  ["db", "conversation::free", "pool.Release();", "pool.Reset();", "conversation::free"],
  ["db", "conversation::add_speaker", "speakers = s;", "speakers = s->next;", "conversation::add_speaker"],
  ["db", "conversation::alloc_speaker", "sizeof(conversation_speaker)", "sizeof(conversation_speaker) + 8", "conversation::alloc_speaker"],
  ["db", "conversation::alloc_topic", "CTOPIC_LISTED | CTOPIC_FRESH", "CTOPIC_LISTED", "conversation::alloc_topic"],
  ["db", "conversation::set_speaker", "journal_updated = 0;", "journal_updated = 2;", "conversation::set_speaker"],
  ["db", "conversation::clear_speaker", "topic = NULL;", ";", "conversation::clear_speaker"],
  ["db", "conversation::set_topic", "t->listed = 0;", "t->listed = 1;", "conversation::set_topic"],
  ["db", "conversation::select_greeting", "if (t)", "if (!t)", "conversation::select_greeting"],
  ["db", "conversation::apply_topic_effects", "r->topic->hidden = 1;", "r->topic->hidden = 0;", "conversation::apply_topic_effects"],
  ["db", "conversation::has_speaker", "return true;", "return false;", "conversation::has_speaker"],
  ["db", "conversation::has_speaker_hash", "hash == name_hash_nocase", "hash != name_hash_nocase", "conversation::has_speaker_hash"],
  ["db", "conversation::first_topic", "(bool)t->listed &&", "(bool)t->initial &&", "conversation::first_topic"],
  ["db", "conversation::next_topic", "(bool)t->listed &&", "(bool)t->initial &&", "conversation::next_topic"],
  ["db", "conversation::add_name", "return name_count - 1;", "return name_count;", "conversation::add_name"],
  ["db", "conversation::find_name", "return -1;", "return -2;", "conversation::find_name"],
  ["db", "conversation::set_topic_available", "t->hidden = 0;", "t->hidden = 1;", "conversation::set_topic_available"],
  ["db", "conversation::find_speaker", "return NULL;", "return speakers;", "conversation::find_speaker"],
  ["db", "conversation::load", "level = -1;", "level = -2;", "conversation::load"],
  ["db", "conversation::save_state", "if (level != -1)", "if (level != -2)", "conversation::save_state"],
  ["db", "conversation::save_topics", "t->name, 2, t->hidden", "t->name, 2, t->initial", "conversation::save_topics"],
  ["db", "conversation::restore_state", "s->greeting = t;", ";", "conversation::restore_state"],
  ["db", "conversation::build_topic_list", "e->topic = t;", "e->topic = NULL;", "conversation::build_topic_list"],
  ["db", "conversation::remove_topic_entry", "list_append(&free_entries, e);", ";", "conversation::remove_topic_entry"],
  ["db", "conversation::farewell", "if (!stristr(text, word))", "if (stristr(text, word))", "conversation::farewell"],
  ["ctl", "conversation_controller::add_talker", "s->kind = kind;", "s->kind = kind + 1;", "add_talker"],
  ["ctl", "conversation_controller::topic_talker", "add_talker(cur_character, 0)", "add_talker(cur_character, 1)", "topic_talker"],
  ["ctl", "conversation_controller::line_talker", "return add_talker(speaker, 1);", "return add_talker(cur_character, 1);", "line_talker"],
  ["ctl", "conversation_controller::update_talk_anims", "line->talker->talking = true;", ";", "update_talk_anims"],
  ["ctl", "conversation_slot::reset", "move = -1;", "move = -2;", "slot_reset"],
  ["ctl", "conversation_controller::open_dialogue", "state = 1;", "state = 4;", "open_dialogue"],
  ["ctl", "conversation_controller::camera_capture", "start = game;", ";", "camera_capture"],
  ["ctl", "conversation_controller::camera_compute_shot", "shot.dir = look - chosen;", "shot.dir = chosen - look;", "camera_compute_shot"],
  ["ctl", "conversation_controller::camera_blend", "t = t * t * 2.0f;", "t = t * t * 2.5f;", "camera_blend"],
  ["ctl", "conversation_controller::camera_update", "camera_view_pos = out.pos;", "camera_view_pos = out.dir;", "camera_update"],
  ["ctl", "conversation_controller::frame", "    busy = 0;\n    return 0;", "    busy = 1;\n    return 0;", "frame"],
  ["ctl", "character_has_ai_goal_10", "!= -1", "== -1", "character_has_ai_goal_10"],
  ["ctl", "conversation_controller::camera_begin", "timer.SetTimeout(4000);", "timer.SetTimeout(4001);", "camera_begin"],
  ["ctl", "conversation_controller::end_cleanup", "cam_mode = 3;", "cam_mode = 2;", "end_cleanup"],
  ["ctl", "conversation_controller::choose_topic", "if (state == 1) {", "if (state != 1) {", "choose_topic"],
  ["ctl", "conversation_controller::request_end", "if (state == 2)", "if (state == 3)", "request_end"],
  ["ctl", "conversation_controller::reset_state", "state = 0;", "state = 1;", "reset_state"],
  ["ctl", "conversation_controller::is_idle", "return state == 0;", "return state != 0;", "is_idle"],
  ["ctl", "conversation_controller::end", "dialogue_selected_topic = 0;", "dialogue_selected_topic = 1;", "end"],
  ["ctl", "conversation_controller::select_topic", "state = 2;", "state = 3;", "select_topic"],
  ["ctl", "conversation_controller::load_for_level", "* 4 + 1]", "* 4 + 2]", "load_for_level"],
  ["ctl", "conversation_begin", "status_effect_cure(8, 1, 0)", "status_effect_cure(8, 0, 0)", "conversation_begin"],
  ["ctl", "cmd_dialogue_make_topic_available", "topic_name, true)", "topic_name, false)", "cmd_dialogue_make_topic_available"],
  ["ctl", "cmd_dialogue_make_topic_unavailable", "topic_name, false)", "topic_name, true)", "cmd_dialogue_make_topic_unavailable"],
  ["ctl", "cmd_dcamera", "command_argument_int <= 2", "command_argument_int <= 1", "cmd_dcamera"],
];

function mutate(text, [, fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const esc = fn.replace(/[:]/g, "\\:");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${esc}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libconversation.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "conversation", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "conversation", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_CONVERSATION"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_conversation.cpp"), join(out, "rust_conversation.o"));
// Every function the glue defines except the shims (rs_conversation_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_conversation_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "conversation", "difftest.cpp"), join(out, "difftest.o"));
const unitObjs = { db: compile(UNITS.db, join(out, "unit-db.o")), ctl: compile(UNITS.ctl, join(out, "unit-ctl.o")) };

function build(objs, tag) {
  const exe = join(out, `conversation-difftest${tag}.exe`);
  const all = [...objs, glueObj, testObj];
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...all, ...extra, lib], { encoding: "latin1" });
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

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build([unitObjs.db, unitObjs.ctl], "");
  console.log(`built ${exe} (${stubs.length} stubs: ${stubs.join(" ")})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[1] === mut || m[4] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[1]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const index = MUTANTS.indexOf(m);
  const file = join(out, `mutant-${m[0]}.cpp`);
  writeFileSync(file, mutate(readFileSync(UNITS[m[0]], "utf8"), m));
  const mobj = compile(file, join(out, `mutant-${m[0]}.o`));
  const { exe } = build([mobj, m[0] === "db" ? unitObjs.ctl : unitObjs.db], "-mutant");
  const r = spawnSync(exe, [opt("--cases", "3000"), opt("--seed", "1"), String(index)], { encoding: "latin1", timeout: 120000 });
  const name = m[4].replace(/[:]/g, "\\:");
  const row = new RegExp(`^\\s+${name}\\s+(\\d+) calls (\\d+) differences`, "m").exec(r.stdout || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status}${r.error ? ", " + r.error.code : ""})`} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
