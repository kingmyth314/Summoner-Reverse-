// The differential test of the Rust port's editor_windows module (2026-12-21, round 13; src/rust/notes/editor_windows.md):
// the lane's 42 functions of game/unnamed_script_editor_0x4de0b0.cpp (script_editor_create_ui, the ambient, door, door lock,
// creature, level item and mode windows, their callbacks, the show / list functions, the two action lists), the C++
// reference body against the Rust export, on random states, with stand-ins that log every call into other C++ and answer
// from a hash of the case and the call's place. See src/rust/pathfinding/src/editor_windows/difftest.cpp. No game files.
// Made from tools/rust-options-difftest.mjs (round 9).
//
//   node tools/rust-editor_windows-difftest.mjs [--cases N (420000)] [--seed S (1)] [--no-run] [--stubs] [--mutate NAME[,NAME..]|A-B|all]
//
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change in
// function NAME (the table below; never in the source tree), and the test must report differences for that function.
// --mutate all runs every mutant in turn (42,000 cases each) and prints one line per mutant; exit code 0 only if every
// mutant was caught. A-B runs the table's rows A to B - 1 (0-41), a comma list those functions (about 45 s a mutant).
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/editor_windows/difftest_root.rs, with
// editor_shared.rs). The unit is compiled with RUST_EDITOR_WINDOWS (the lane's bodies become cpp_<name>); the glue is not
// linked: the test's own public names call the C++ bodies, so a callback both sides store is the same address. The world
// the test compares includes every data object the unit defines (read from the unit's object with llvm-nm, written to
// world_unit.cpp). Functions nothing here defines are generated as stubs that return 0 (named by a first link; --stubs
// lists them). The exe is linked like the game (image base 0x400000, not large-address aware) so the 32-bit pointer
// fields (PTR32) hold the test's addresses. Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm
// target. Output: build/editor_windows-difftest. Exit code: the test's (0 = no difference). It links an exe: run it
// through the build lock.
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
const out = join(repo, "build", "editor_windows-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = { editor: join(src, "game", "unnamed_script_editor_0x4de0b0.cpp") };

// One deliberate change per tested function: [unit, function, text in its body, replacement]. Applied to the first
// match after the function's definition line.
const MUTANTS = [
  ["editor", "script_editor_decimal_filter_cb", "if (strlen(dot) > 1)", "if (strlen(dot) > 2)"],
  ["editor", "script_editor_create_ui", "script_editor_door_skill_inputbox.max_length = 4;", "script_editor_door_skill_inputbox.max_length = 5;"],
  ["editor", "script_editor_mode_button_cb", "select_by_data(script_editor_mode, true);", "select_by_data(script_editor_mode, false);"],
  ["editor", "script_editor_ambient_name_cb", "script_editor_ambient_min_range_inputbox.set_focus();", "script_editor_ambient_volume_inputbox.set_focus();"],
  ["editor", "script_editor_ambient_listbox_cb", "if (event == UI_EVENT_LIST_SELECT)", "if (event == UI_EVENT_LIST_DBLCLICK)"],
  ["editor", "script_editor_ambient_field_cb", "v < 0.1f)", "v < 0.2f)"],
  ["editor", "script_editor_ambient_ok", "* 1000.0);", "* 100.0);"],
  ["editor", "script_editor_ambient_cancel_cb", "script_editor_ambient_window.set_disabled(true);", "script_editor_ambient_window.set_disabled(false);"],
  ["editor", "script_editor_choice_ok_cb", "if (value == script_editor_choice_ok_button.id && event == UI_EVENT_PRESSED)", "if (value == script_editor_choice_ok_button.id && event != UI_EVENT_PRESSED)"],
  ["editor", "script_editor_choice_cancel_cb", "event == UI_EVENT_PRESSED", "event == UI_EVENT_LIST_SELECT"],
  ["editor", "script_editor_choice_listbox_cb", "if (event != UI_EVENT_LIST_DBLCLICK)", "if (event != UI_EVENT_LIST_SELECT)"],
  ["editor", "script_editor_door_sound_radio_cb", "if (event != 0x13)", "if (event != 0x14)"],
  ["editor", "script_editor_door_sound_inputbox_cb", "script_editor_door_key_inputbox.clear_focus();", "script_editor_door_sound_inputbox.clear_focus();"],
  ["editor", "script_editor_door_sound_listbox_cb", "&& event == UI_EVENT_LIST_SELECT", "&& event == UI_EVENT_LIST_DBLCLICK"],
  ["editor", "script_editor_door_field_cb", "&& v < 0.1f)", "&& v < 0.2f)"],
  ["editor", "script_editor_door_locked_cb", "script_editor_door_key_listbox.set_visible(locked);", "script_editor_door_key_listbox.set_visible(!locked);"],
  ["editor", "script_editor_door_skill_cb", "n = 1000;", "n = 1001;"],   // (n > 999 was an equivalent mutant: 1000 stays 1000)
  ["editor", "script_editor_door_key_cb", "script_editor_door_sound_inputbox.set_focus();", "script_editor_door_skill_inputbox.set_focus();"],
  ["editor", "script_editor_door_key_listbox_cb", "event == UI_EVENT_LIST_SELECT", "event == UI_EVENT_LIST_DBLCLICK"],
  ["editor", "script_editor_door_ok", "d->lock = skill * 0.01f;", "d->lock = skill * 0.02f;"],
  ["editor", "script_editor_door_cancel_cb", "script_editor_door_window.set_disabled(true);", "script_editor_door_window.set_disabled(false);"],
  ["editor", "script_editor_door_item_cb", "if (ui_key != KEY_TAB && ui_key == KEY_ENTER)", "if (ui_key == KEY_TAB || ui_key == KEY_ENTER)"],
  ["editor", "script_editor_door_lock_item_listbox_cb", "event == UI_EVENT_LIST_SELECT", "event == UI_EVENT_LIST_DBLCLICK"],
  ["editor", "script_editor_door_lock_give_checkbox_cb", "set_text(\"1\");", "set_text(\"2\");"],
  ["editor", "script_editor_door_lock_value_cb", "sprintf(buf, \"%d\", atoi(g->get_text()));", "sprintf(buf, \"%d\", atoi(g->get_text()) + 1);"],
  ["editor", "script_editor_door_lock_ok_cb", "rec->gold = 0;", "rec->gold = 1;"],
  ["editor", "script_editor_door_lock_remove_cb", "lc_entry_clear((lobj *)script_editor_sel.object);", "lc_entry_clear(NULL);"],
  ["editor", "script_editor_creature_level_cb", "level = 0;", "level = 1;"],   // (level < 1 was an equivalent mutant: 0 stays 0)
  ["editor", "script_editor_creature_ok", "c->info->max_hp * scale + 0.5f", "c->info->max_hp * scale + 0.4f"],
  ["editor", "script_editor_creature_cancel_cb", "script_editor_creature_window.set_disabled(true);", "script_editor_creature_window.set_disabled(false);"],
  ["editor", "script_editor_level_item_cb", "script_editor_level_item_count_inputbox.set_focus();", "script_editor_level_item_ok_button.set_focus();"],
  ["editor", "script_editor_level_item_listbox_cb", "event == UI_EVENT_LIST_SELECT", "event == UI_EVENT_LIST_DBLCLICK"],
  ["editor", "script_editor_level_item_count_cb", "script_editor_level_item_ok_button.set_focus();", "script_editor_level_item_name_inputbox.set_focus();"],
  ["editor", "script_editor_level_item_ok", "li->flag_level = -1;", "li->flag_level = 0;"],
  ["editor", "script_editor_level_item_cancel_cb", "script_editor_level_item_window.set_disabled(true);", "script_editor_level_item_window.set_disabled(false);"],
  ["editor", "script_editor_show_creature_info", "sprintf(buf, \"(default level = %d)\"", "sprintf(buf, \"(default level = %i )\""],
  ["editor", "script_editor_show_level_item", "set_text(\"1\");", "set_text(\"0\");"],
  ["editor", "script_editor_list_ambient_sounds", "float min_range = 1.0f,", "float min_range = 1.5f,"],
  ["editor", "script_editor_list_door_sounds", "sprintf(num, \"%d\", (int)(d->lock * 100.0f));", "sprintf(num, \"%d\", (int)(d->lock * 10.0f));"],
  ["editor", "script_editor_show_door_lock", "if (rec->gold != 0)", "if (rec->gold > 1)"],
  ["editor", "script_editor_fill_action_list", "if (so->num_actions < 54)", "if (so->num_actions < 53)"],
  ["editor", "script_editor_fill_action_lists", "script_editor_pick_filter = 2;", "script_editor_pick_filter = 3;"],
];

function mutate(text, [, fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const f = from.replace(/\r\n/g, "\n"), r = to.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(f, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + r + t.slice(at + f.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libeditor_windows.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "editor_windows", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "editor_windows", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_EDITOR_WINDOWS"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "editor_windows", "difftest.cpp"), join(out, "difftest.o"));

// The unit's data (its whole .bss and .data, from the first external symbol in each to the section's end; COFF symbols
// have no sizes), as the world's first ranges.
function worldObj(unitObj, tag) {
  const od = (a) => spawnSync(join(CLANG, "llvm-objdump.exe"), [a, unitObj], { encoding: "latin1" }).stdout || "";
  const secs = new Map();   // objdump -t's 1-based section number -> { name, size }
  for (const l of od("-h").split(/\r?\n/)) {
    const m = /^\s*(\d+) (\.bss|\.data)\s+([0-9a-f]+)\s/.exec(l);
    if (m) secs.set(Number(m[1]) + 1, { name: m[2], size: parseInt(m[3], 16) });
  }
  const first = new Map();
  for (const l of od("-t").split(/\r?\n/)) {
    const m = /\(sec\s+(\d+)\).*\(scl\s+2\) \(nx \d+\) 0x([0-9a-f]+) (\S+)$/.exec(l);
    if (!m || !secs.has(Number(m[1]))) continue;
    const s = Number(m[1]), a = parseInt(m[2], 16);
    if (!first.has(s) || a < first.get(s).a) first.set(s, { a, name: m[3] });
  }
  const syms = [...first].map(([s, f]) => ({ name: f.name, size: secs.get(s).size - f.a, sec: secs.get(s).name, a: f.a }));
  if (syms.length !== 2 || syms.some((s) => s.size <= 0)) { console.error("the unit's .bss / .data not found", syms); process.exit(1); }
  const lines = ["// Generated by tools/rust-editor_windows-difftest.mjs: the unit's data objects.",
    "struct wrange { void *p; unsigned long long n; };"];
  syms.forEach((s, i) => lines.push(`extern "C" unsigned char ws_${i}[] __asm__("${s.name}");`));
  lines.push(`extern "C" const wrange world_unit[] = {`, ...syms.map((s, i) => `    { ws_${i}, ${s.size} },`), `};`,
    `extern "C" const int world_unit_count = ${syms.length};`);
  const f = join(out, `world_unit${tag}.cpp`);
  writeFileSync(f, lines.join("\n") + "\n");
  return compile(f, join(out, `world_unit${tag}.o`));
}

function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, f]) => compile(f, join(out, `unit-${k}${tag}.o`)));
  const objs = [...unitObjs, worldObj(unitObjs[0], tag), testObj];
  const exe = join(out, `editor_windows-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib,
    "-Wl,--image-base,0x400000", "-Wl,-Xlink=-largeaddressaware:no", "-Wl,-Xlink=-highentropyva:no"], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
  // Function stubs return 0 (eax and xmm0), so a stub's answer is the same on both sides.
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\txorl\t%eax, %eax\n\txorps\t%xmm0, %xmm0\n\tretq\n`).join("") +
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
  const { exe, stubs } = build(units, "");
  console.log(`built ${exe} (${stubs.length} stubs${args.includes("--stubs") ? `: ${stubs.join(" ")}` : ""})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "420000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : /^\d+-\d+$/.test(mut) ? MUTANTS.slice(...mut.split("-").map(Number))
  : MUTANTS.filter((m) => mut.split(",").includes(m[1]));
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[1]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, `mutant-${m[0]}.cpp`);
  writeFileSync(file, mutate(readFileSync(units[m[0]], "utf8"), m));
  const { exe } = build({ ...units, [m[0]]: file }, "-mutant");
  const r = spawnSync(exe, [opt("--cases", "42000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("editor_windows difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
