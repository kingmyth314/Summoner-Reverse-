// The differential test of the Rust port's editor_world module (2026-12-21, round 13; src/rust/notes/editor_world.md):
// the lane's 43 functions (the script editor's frame, input, picking, drawing, placing and deleting, the ray tests, the
// sphere and box drawing, the small widget helpers) on random states, the C++ reference body against the Rust export,
// with stand-ins that log every call into other C++ (the lane's own public names included) and answer from a hash of
// the case and the call's place. See src/rust/pathfinding/src/editor_world/difftest.cpp. No game files.
// Made from tools/rust-console_saves-difftest.mjs (round 12).
//
//   node tools/rust-editor_world-difftest.mjs [--cases N (43000)] [--seed S (1)] [--no-run] [--stubs] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change in
// function NAME (the table below; never in the source tree), and the test must report differences for that function.
// --mutate all runs every mutant in turn (8,600 cases each: 200 of the function); exit code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/editor_world/difftest_root.rs). The units are
// compiled with RUST_EDITOR_WORLD (their bodies become cpp_<name>) and with the define of each unit's other ported
// functions, so the public names the test's stand-ins define are free: the script editor also with RUST_EDITOR_FILES and
// RUST_EDITOR_WINDOWS, the ray tests with RUST_ENGINE_MISC, the emitters with RUST_GAME_SOUND, the UI manager with
// RUST_UI_WIDGETS, the window with RUST_UI_WINDOW, the button with RUST_UI_GADGET, the line unit with RUST_VFX_LINES, the
// cutscene script with RUST_GAME_MISC and RUST_PATH_ASSETS. Game functions and data nothing here defines are generated
// as stubs. Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output:
// build/editor_world-difftest. It links an exe: run it through the build lock.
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
const out = join(repo, "build", "editor_world-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
// [file, extra defines]
const units = {
  editor: [join(src, "game", "unnamed_script_editor_0x4de0b0.cpp"), ["RUST_EDITOR_FILES", "RUST_EDITOR_WINDOWS"]],
  cutscene_script: [join(src, "game", "unnamed_cutscene_script_0x4ed050.cpp"), ["RUST_GAME_MISC", "RUST_PATH_ASSETS"]],
  gr_line: [join(src, "vsdk", "unnamed_gr_line_0x53e520.cpp"), ["RUST_VFX_LINES"]],
  ix: [join(src, "vsdk", "unnamed_ix_0x53ac20.cpp"), ["RUST_ENGINE_MISC"]],
  emitter: [join(src, "vsdk", "unnamed_sound_emitter_0x546150.cpp"), ["RUST_GAME_SOUND"]],
  button: [join(src, "vsdk", "unnamed_ui_button_0x526940.cpp"), ["RUST_UI_GADGET", "RUST_OBJECT_LIFE"]],
  ui_manager: [join(src, "vsdk", "unnamed_ui_manager_0x52f570.cpp"), ["RUST_UI_WIDGETS"]],
  window: [join(src, "vsdk", "window.cpp"), ["RUST_UI_WINDOW", "RUST_OBJECT_LIFE"]],
};

// One deliberate change per tested function: [unit, function, text in its body, replacement, row name].
const MUTANTS = [
  ["cutscene_script", "cutscene_script_rewind_actors", "c->flags &= ~0x1000;", "c->flags &= ~0x1001;"],
  ["editor", "script_editor_handle_input", "game_camera.set_follow_flags(false, false);", "game_camera.set_follow_flags(false, true);"],
  ["editor", "script_editor_draw_navpoints", "gr_set_color(0x28, 0xa0, 0x28, 0xff);", "gr_set_color(0x28, 0xa0, 0x29, 0xff);"],
  ["editor", "script_editor_on_delete", "script_objects[index].num_actions = 0;", "script_objects[index].num_actions = 1;"],
  ["editor", "script_editor_frame", "gr_string(2, 2, script_editor_status_text, -1, gr_string_mode);", "gr_string(2, 3, script_editor_status_text, -1, gr_string_mode);"],
  ["editor", "script_editor_add_navpoint", "sprintf(name, \"$ambient%.3d\", i);", "sprintf(name, \"$ambient%.2d\", i);"],
  ["editor", "script_editor_pick_hover", "script_editor_pick_distance = 9.9e10f;", "script_editor_pick_distance = 9.8e10f;"],
  ["editor", "script_editor_draw_marker", "gr_line_3d(&v[4], &v[1], mode);", "gr_line_3d(&v[4], &v[2], mode);"],
  ["editor", "script_editor_update_buttons", "script_editor_pick_filter = 3;", "script_editor_pick_filter = 4;"],
  ["editor", "script_editor_place_creature", "nc->set_team(2);", "nc->set_team(3);"],
  ["editor", "script_editor_navpoint_in_use", "if (level_triggers[i].type == 1 && level_triggers[i].nav == np) {", "if (level_triggers[i].type == 2 && level_triggers[i].nav == np) {"],
  ["editor", "script_replace_navpoint_references", "c->start_navpoint = to;", "c->start_navpoint = from;"],
  ["editor", "script_editor_select_prev", "script_editor_sel.object = &cutscene_navpoints[cutscene_navpoint_count - 1];", "script_editor_sel.object = &cutscene_navpoints[cutscene_navpoint_count - 2];"],
  ["editor", "script_editor_ray_hit_object", "script_editor_hover.size = *size;", "script_editor_hover.size = *pos;"],
  ["editor", "script_editor_on_new", "script_editor_pick_filter = 2;", "script_editor_pick_filter = 1;"],
  ["editor", "script_editor_show_selection_panel", "script_editor_name_inputbox.max_length = 0xe;", "script_editor_name_inputbox.max_length = 0xf;"],
  ["editor", "script_editor_select_next", "script_editor_sel.object = cutscene_navpoints;", "script_editor_sel.object = navpoints;"],
  ["editor", "script_editor_focus_selection", "script_editor_sel.size.set(0.8f, 0.4f, 0.8f);", "script_editor_sel.size.set(0.8f, 0.5f, 0.8f);"],
  ["editor", "navpoint_set_name", "strcpy(((navpoint *)script_editor_sel.object)->name, name);", "strcpy(((navpoint *)script_editor_sel.object)->name, \"x\");"],
  ["editor", "cmd_render_s3d_navpoints", "Render_s3d_navpoints = false;", "Render_s3d_navpoints = true;"],
  ["editor", "script_editor_select_first", "script_editor_sel.kind = SE_PICK_CHARACTER;", "script_editor_sel.kind = SE_PICK_NAVPOINT;"],
  ["editor", "script_editor_add_camera_navpoint", "np->layer = -1;", "np->layer = 0;"],
  ["editor", "script_editor_on_pos_ori", "script_editor_y_button.toggle_latched();", "script_editor_y_button.set_latched(true);"],
  ["editor", "script_editor_clear_selection", "script_editor_cur_action = NULL;", "script_editor_cur_action = script_editor_cur_action;"],
  ["editor", "script_editor_on_prev_next", "if (event != UI_EVENT_PRESSED)", "if (event == 0x14)"],
  ["editor", "script_editor_no_window_open", "&& script_editor_new_window.is_disabled())", ")"],
  ["editor", "script_editor_on_time_back", "level_script_restart();", "level_script_restart(); level_script_restart();"],
  ["editor", "script_editor_name_inputbox_cb", "if (ui_key == KEY_ESC || ui_key == KEY_ENTER) {", "if (ui_key == KEY_ESC) {"],
  ["editor", "script_editor_on_pause", "game_pause(0, 0);", "game_pause(0, 1);"],
  ["editor", "script_editor_set_status", "script_editor_status_timer.SetTimeout(2000);", "script_editor_status_timer.SetTimeout(2001);"],
  ["gr_line", "gr_draw_sphere", "clamp_int(&nsegs, 5, 32);", "clamp_int(&nsegs, 5, 31);"],
  ["gr_line", "gr_draw_arrow_3d", "gr_line_3d(&v[3], &v[7], mode);", "gr_line_3d(&v[3], &v[6], mode);"],
  ["ix", "ix_ray_boundingbox", "max_t[i] = (candidate[i] - o[i]) / d[i];", "max_t[i] = (float)(candidate[i] - o[i]) / d[i];"],
  ["ix", "ix_ray_sphere", "thc2 = r2 - (c - tca * tca);", "thc2 = r2 - (float)(c - tca * tca);"],
  ["ix", "ix_ray_box_oriented", "lo = *size * -0.5f;", "lo = *size * -0.25f;"],
  ["emitter", "sound_emitter_get_sound", "if (emitter >= 0 && emitter < SOUND_MAX_EMITTERS)", "if (emitter > 0 && emitter < SOUND_MAX_EMITTERS)"],
  ["emitter", "sound_emitter_get_repeat_delay", "return 0;", "return -1;"],
  ["button", "ui_button::set_latched", "flags &= ~UI_BUTTON_LATCHED;", "flags &= ~(UI_BUTTON_LATCHED | 1);"],
  ["button", "ui_button::is_latched", "if (hidden)", "if (!hidden && 0)"],
  ["button", "ui_button::toggle_latched", "flags |= UI_BUTTON_LATCHED;", "flags |= UI_BUTTON_LATCHED | 2;"],
  ["ui_manager", "ui_get_top_modal_window", "&& win->is_shown() && !win->is_disabled())", "&& win->is_shown())"],
  ["window", "ui_window::is_shown", "if (!win->is_disabled() && (win->flags & UI_WINDOW_MODAL))", "if (!win->is_disabled())"],
  ["window", "ui_window::find_gadget_by_id", "if (id < 0)", "if (id < 1)"],
];

function mutate(text, [, fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const f = from.replace(/\r\n/g, "\n"), r = to.replace(/\r\n/g, "\n");
  const esc = fn.replace(/[~]/g, "\\~");
  const pat = /^\w/.test(fn) && !fn.includes("::") ? `\\b${esc}` : esc;
  const def = new RegExp(`^(?:[A-Za-z_][\\w \\*:]*)?${pat}\\([^;{]*\\)?\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(f, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + r + t.slice(at + f.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libeditor_world.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "editor_world", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "editor_world", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const base = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_EDITOR_WORLD"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...base, ...extra.map((d) => `-D${d}`), "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "editor_world", "difftest.cpp"), join(out, "difftest.o"));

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
  const exe = join(out, `editor_world-difftest${tag}.exe`);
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
  const r = spawnSync(exe, [opt("--cases", "43000"), opt("--seed", "1")], { stdio: "inherit" });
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
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "8600" : "43000"), opt("--seed", "1")], { encoding: "latin1" });
  const name = (m[4] || m[1]).replace(/[~]/g, "\\~");
  const row = new RegExp(`^\\s+${name.replace(/[:]/g, "\\:")}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("editor_world difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[4] || m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
