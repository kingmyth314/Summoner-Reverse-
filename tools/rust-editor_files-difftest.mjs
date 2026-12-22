// The differential test of the Rust port's editor_files module (2026-12-21, round 13; src/rust/notes/editor_files.md): the
// lane's 54 functions (the script editor's file writers, Save and Load, the dialogs that change scripts, the message boxes) on
// made-up worlds, the C++ reference body against the Rust export, with stand-ins that log every call into other C++ (the lines
// File::write_line gets included) and answer from a hash of the case and the call's place. See
// src/rust/pathfinding/src/editor_files/difftest.cpp. No game files. Made from tools/rust-console_saves-difftest.mjs (round 12).
//
//   node tools/rust-editor_files-difftest.mjs [--cases N (54000)] [--seed S (1)] [--no-run] [--stubs] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change in
// function NAME (the table below; never in the source tree), and the test must report differences for that function.
// --mutate all runs every mutant in turn (10,800 cases each); exit code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/editor_files/difftest_root.rs). The script editor's unit
// is compiled with RUST_EDITOR_FILES, RUST_EDITOR_WINDOWS and RUST_EDITOR_WORLD (every lane's bodies become cpp_<name>, so the
// public names the lane calls are the test's stand-ins), the dialogs' unit with RUST_EDITOR_FILES. The glue is not linked (the
// test defines its three shims). Game functions and data nothing here defines are generated as stubs. Needs CLANG_DIR
// (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/editor_files-difftest. It links an exe: run it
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
const out = join(repo, "build", "editor_files-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
// [file, extra defines]
const units = {
  editor: [join(src, "game", "unnamed_script_editor_0x4de0b0.cpp"), ["RUST_EDITOR_WINDOWS", "RUST_EDITOR_WORLD"]],
  dialogs: [join(src, "game", "unnamed_editor_dialogs_0x430bc0.cpp"), []],
};

// One deliberate change per tested function: [unit, function, text in its body, replacement].
const MUTANTS = [
  ["dialogs", "editor_dialog_show", "h = title_h + text_h + 65;", "h = title_h + text_h + 66;"],
  ["dialogs", "editor_dialog_destroy", "delete d->buttons[2];", "delete d->buttons[1];"],
  ["dialogs", "editor_dialog_handle_event", "result = d->callbacks[1](event, value);\n            if (event == UI_EVENT_PRESSED) {\n                d->closed = true;\n                return true;\n            }\n            break;\n        }\n        break;", "result = d->callbacks[2](event, value);\n            if (event == UI_EVENT_PRESSED) {\n                d->closed = true;\n                return true;\n            }\n            break;\n        }\n        break;"],
  ["dialogs", "editor_dialog_init", "editor_dialog_colors[4].set(0x30, 0x30, 0x30, 0xff);", "editor_dialog_colors[4].set(0x30, 0x31, 0x30, 0xff);"],
  ["dialogs", "editor_dialogs_free_closed", "if (cur->closed) {", "if (!cur->closed) {"],
  ["editor", "script_write_level_script", "f.write_line(\"#Clicks\", -1);", "f.write_line(\"#Click\", -1);"],
  ["editor", "level_items_write_table", "if (li->count > 1) {", "if (li->count > 2) {"],
  ["editor", "script_write_objects", "f->write_line(\"+Miniboss\", -1);", "f->write_line(\"+MiniBoss\", -1);"],
  ["editor", "script_create", "script_editor_cur_script->trigger_level = -1;", "script_editor_cur_script->trigger_level = 0;"],
  ["editor", "script_write_level_table", "out.write_line(\"//-------------\", -1);\n    out.write_line(NULL, -1);", "out.write_line(\"//------------\", -1);\n    out.write_line(NULL, -1);"],
  ["editor", "script_editor_edit_button_cb", "SE_PARAM_INT(0, \"visits\", a->arg0c);", "SE_PARAM_INT(0, \"visit\", a->arg0c);"],
  ["editor", "script_editor_apply_action_params", "a->arg0c = script_editor_action_type_listbox.get_selected()->data;", "a->arg0c = script_editor_action_type_listbox.get_selected()->data + 1;"],
  ["editor", "script_save_files", "sprintf(temp_name, \"%d.int\", i++);\n            } while (temp.find(temp_name, path_tables));", "sprintf(temp_name, \"%d.int\", ++i);\n            } while (temp.find(temp_name, path_tables));"],
  ["editor", "script_editor_action_type_allowed", "if (c->info->species >= 0x57 && c->info->species <= 0x5a)", "if (c->info->species >= 0x57 && c->info->species <= 0x59)"],
  ["editor", "script_remove_redundant_npc_navpoints", "if (_strnicmp(np->name, \"$npc\", 4) != 0)", "if (_strnicmp(np->name, \"$npc\", 3) != 0)"],
  ["editor", "script_action_format", "strcat(buf, \" run\");\n        break;\n    case SCRIPT_ACTION_WANDER_FOR:", "strcat(buf, \" runs\");\n        break;\n    case SCRIPT_ACTION_WANDER_FOR:"],
  ["editor", "script_editor_script_name_cb", "SE_COMPLETE(script_editor_load_name_inputbox, script_editor_load_listbox,", "SE_COMPLETE(script_editor_load_name_inputbox, script_editor_action_listbox,"],
  ["editor", "script_editor_delete_selected_action", "script_object_count--;", "script_object_count -= 2;"],
  ["editor", "script_write_navpoint", "if (np->layer >= 0) {", "if (np->layer > 0) {"],
  ["editor", "script_editor_params_ok_cb", "a->flag14 = false;", "a->flag14 = true;"],
  ["editor", "script_save", "SE_SAVE_ERROR(\"Error occurred while writing \\\"%s\\\".\", table_name);", "SE_SAVE_ERROR(\"Error occurred while writing \\\"%s\\\".\", filename);"],
  ["editor", "script_editor_add_action_cb", "script_editor_action_list_kind = 1;", "script_editor_action_list_kind = 2;"],
  ["editor", "script_editor_list_scripts_filter_cb", "if (tf.Open(node->name, path_scripts) == 0 && tf.Accept(\"$Level:\")) {", "if (tf.Open(node->name, path_scripts) == 0 && tf.Accept(\"$level:\")) {"],
  ["editor", "script_editor_save_name_cb", "script_editor_save_filename_inputbox.set_text(\"*** INVALID FILENAME ***\");", "script_editor_save_filename_inputbox.set_text(\"*** INVALID FILE NAME ***\");"],
  ["editor", "script_editor_params_window_cb", "script_editor_param_inputboxes[(i + 1) % script_editor_param_field_count].set_focus();", "script_editor_param_inputboxes[i % script_editor_param_field_count].set_focus();"],
  ["editor", "script_editor_show_script_dialog", "script_editor_save_ok_button.set_focus();", "script_editor_save_cancel_button.set_focus();"],
  ["editor", "script_character_uses_navpoint", "if (c->type == 7)", "if (c->type == 6)"],
  ["editor", "script_editor_action_down_cb", "next->data--;", "next->data++;"],
  ["editor", "script_editor_action_up_cb", "prev->data++;", "prev->data--;"],
  ["editor", "script_editor_list_scripts", "e->set_font(font_small);\n    }\n    script_editor_load_ok_button.set_hidden(true);", "e->set_font(font_small + 1);\n    }\n    script_editor_load_ok_button.set_hidden(true);"],
  ["editor", "script_editor_save_kind_radio_cb", "script_editor_save_name_inputbox.max_length = 0x20 - strlen(\"_cscript.tbl\");", "script_editor_save_name_inputbox.max_length = 0x20 - strlen(\"_script.tbl\");"],
  ["editor", "script_editor_close", "script_editor_door_lock_window.dtor();", "script_editor_door_window.dtor();"],
  ["editor", "script_editor_store_string", "if (a->text != NULL && strlen(s) <= strlen(a->text)) {", "if (a->text != NULL && strlen(s) < strlen(a->text)) {"],
  ["editor", "script_editor_load_selected_script", "if (the_cutscene.set_data_path(script_editor_load_name_inputbox.get_text()) < 0)", "if (the_cutscene.set_data_path(script_editor_load_name_inputbox.get_text()) < -1)"],
  ["editor", "script_editor_delete_action_cb", "script_editor_sel_action_index = 0;", "script_editor_sel_action_index = 1;"],
  ["editor", "script_editor_action_window_cb", "if (event == 0xa) {", "if (event == 0xb) {"],
  ["editor", "script_editor_load_listbox_cb", "script_editor_load_ok_button.set_visible(true);\n        return true;\n    case UI_EVENT_LIST_DBLCLICK:", "script_editor_load_ok_button.set_hidden(true);\n        return true;\n    case UI_EVENT_LIST_DBLCLICK:"],
  ["editor", "script_editor_default_action_navpoint", "return &cutscene_navpoints[cutscene_navpoint_count - 1];", "return &cutscene_navpoints[0];"],
  ["editor", "script_editor_cutscene_button_cb", "if (script_editor_sel.kind == SE_PICK_CHARACTER)\n            script_editor_fill_action_list();", "if (script_editor_sel.kind != SE_PICK_CHARACTER)\n            script_editor_fill_action_list();"],
  ["editor", "script_editor_save_ok_cb", "if (value == script_editor_save_ok_button.id && event == UI_EVENT_PRESSED) {", "if (value == script_editor_save_cancel_button.id && event == UI_EVENT_PRESSED) {"],
  ["editor", "script_editor_save_button_cb", "game_pause(0, 0);\n        script_editor_show_script_dialog();", "game_pause(0, 1);\n        script_editor_show_script_dialog();"],
  ["editor", "script_editor_on_load", "game_pause(0, 0);\n        script_editor_list_scripts();", "game_pause(1, 0);\n        script_editor_list_scripts();"],
  ["editor", "script_editor_new_listbox_cb", "if (script_editor_new_listbox.id == value && event == UI_EVENT_LIST_DBLCLICK) {", "if (script_editor_new_listbox.id == value && event == UI_EVENT_LIST_SELECT) {"],
  ["editor", "script_editor_new_ok_cb", "script_editor_new_selection = script_editor_new_listbox.get_selected()->data;\n        script_editor_new_window.set_disabled(true);\n        return true;\n    }\n    return false;\n}\n\n#ifdef RUST_EDITOR_FILES\n#define script_editor_new_cancel_cb", "script_editor_new_selection = script_editor_new_listbox.get_selected()->data + 1;\n        script_editor_new_window.set_disabled(true);\n        return true;\n    }\n    return false;\n}\n\n#ifdef RUST_EDITOR_FILES\n#define script_editor_new_cancel_cb"],
  ["editor", "script_editor_load_ok_cb", "if (value == script_editor_load_ok_button.id && event == UI_EVENT_PRESSED) {", "if (value == script_editor_load_cancel_button.id && event == UI_EVENT_PRESSED) {"],
  ["editor", "script_editor_new_cancel_cb", "script_editor_new_button.set_latched(false);", "script_editor_new_button.set_latched(true);"],
  ["editor", "script_editor_save_cancel_cb", "if (value == script_editor_save_cancel_button.id && event == UI_EVENT_PRESSED) {\n        script_editor_save_window.set_disabled(true);", "if (value == script_editor_save_cancel_button.id && event == UI_EVENT_PRESSED) {\n        script_editor_save_window.set_disabled(false);"],
  ["editor", "script_editor_load_cancel_cb", "if (value == script_editor_load_cancel_button.id && event == UI_EVENT_PRESSED) {\n        script_editor_load_window.set_disabled(true);\n        return true;", "if (value == script_editor_load_cancel_button.id && event == UI_EVENT_PRESSED) {\n        script_editor_load_window.set_disabled(true);\n        return false;"],
  ["editor", "script_editor_params_cancel_cb", "script_editor_params_window.set_disabled(true);\n        return true;\n    }\n    return false;\n}\n\n// The mode choice", "script_editor_params_window.set_enabled(true);\n        return true;\n    }\n    return false;\n}\n\n// The mode choice"],
  ["editor", "script_editor_change_cb", "if (value == script_editor_change_button.id && event == UI_EVENT_PRESSED) {", "if (value == script_editor_change_button.id || event == UI_EVENT_PRESSED) {"],
  ["editor", "script_editor_load_kind_radio_cb", "if (event == 0x13) {\n        script_editor_list_scripts();", "if (event == 0x14) {\n        script_editor_list_scripts();"],
  ["editor", "script_editor_sync_cutscene_button", "if (cutscene_script_is_active())", "if (!cutscene_script_is_active())"],
  ["editor", "qsort_cmp_strptr", "return strcmp(*(const char **)a, *(const char **)b);", "return strcmp(*(const char **)b, *(const char **)a);"],
  ["editor", "cmd_remove_nav", "    script_remove_redundant_npc_navpoints();\n}", "    script_remove_redundant_npc_navpoints();\n    script_remove_redundant_npc_navpoints();\n}"],
];

function mutate(text, [, fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const f = from.replace(/\r\n/g, "\n"), r = to.replace(/\r\n/g, "\n");
  const def = new RegExp(`^(?:[A-Za-z_][\\w \\*:]*)?\\b${fn}\\([^;{]*\\)?\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(f, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + r + t.slice(at + f.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libeditor_files.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "editor_files", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-A", "warnings", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "editor_files", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const base = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_EDITOR_FILES"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...base, ...extra.map((d) => `-D${d}`), "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "editor_files", "difftest.cpp"), join(out, "difftest.o"),
  ["RUST_EDITOR_WINDOWS", "RUST_EDITOR_WORLD"]);

const objCache = {};
function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, [f, defs]]) => {
    const obj = join(out, `unit-${k}${f.includes("mutant-") ? "-mutant" : ""}.o`);
    if (!f.includes("mutant-") && objCache[k]) return objCache[k];
    compile(f, obj, defs);
    if (!f.includes("mutant-")) objCache[k] = obj;
    return obj;
  });
  const objs = [...unitObjs, testObj];
  const exe = join(out, `editor_files-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  // Functions: mangled C++ names, and the C names of other modules' glue (rs_*, *_cb_*). The rest are data.
  const isFn = (s) => s.startsWith("_Z") || /^(rs_|exp_|modern_|rust_)/.test(s);
  const fns = stubs.filter(isFn), data = stubs.filter((s) => !isFn(s));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\txorl\t%eax, %eax\n\tretq\n`).join("") +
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
  const r = spawnSync(exe, [opt("--cases", "54000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[1] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[1]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, `mutant-${m[0]}.cpp`);
  writeFileSync(file, mutate(readFileSync(units[m[0]][0], "utf8"), m));
  const { exe } = build({ ...units, [m[0]]: [file, units[m[0]][1]] }, "-mutant");
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "10800" : "54000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("editor_files difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
