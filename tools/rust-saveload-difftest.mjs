// The differential test of the Rust port's saveload module (2026-12-17, round 9; src/rust/notes/saveload.md): the 36
// ported functions of game/new_saveload.cpp (the save and load screen, screen 8) on random states, the C++ reference
// body against the Rust export, with stand-ins that log every call into other C++ and answer from a hash of the case
// and the call's place. See src/rust/pathfinding/src/saveload/difftest.cpp. No game files. Made from
// tools/rust-status-difftest.mjs (round 8).
//
//   node tools/rust-saveload-difftest.mjs [--cases N (360000)] [--seed S (1)] [--no-run] [--stubs] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change in
// function NAME (the table below; never in the source tree), and the test must report differences for that function.
// --mutate all runs every mutant in turn (36,000 cases each) and prints one line per mutant; exit code 0 only if every
// mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/saveload/difftest_root.rs). The unit is
// compiled with RUST_SAVELOAD (its bodies become cpp_<name>), the glue modern/rust_saveload.cpp for the Rust's shims;
// the glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own public
// names, which call the C++ bodies, win. Game functions and data nothing here defines are generated as stubs (named by
// a first link; --stubs lists them). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target.
// Output: build/saveload-difftest. Exit code: the test's (0 = no difference). It links an exe: run it through the build
// lock.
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
const out = join(repo, "build", "saveload-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = { saveload: join(src, "game", "new_saveload.cpp") };

// One deliberate change per tested function: [unit, function, text in its body, replacement]. Applied to the first
// match after the function's definition line.
const MUTANTS = [
  ["saveload", "saveload_load_bitmaps", "saveload_thumb_bm_h = (int)(saveload_thumb_bm_h * scale);", "saveload_thumb_bm_h = (int)(saveload_thumb_bm_h * scale + 0.5f);"],
  ["saveload", "saveload_init", "saveload_pressed_button = -1;", "saveload_pressed_button = -2;"],
  ["saveload", "saveload_update_save_button", "savegame_location_allowed() == 0", "savegame_location_allowed() <= 0"],
  ["saveload", "saveload_refresh", "saveload_load_thumbnail(0);", "saveload_load_thumbnail(1);"],
  ["saveload", "saveload_update_mode_buttons", "saveload_buttons[13].flags |= 1;", "saveload_buttons[12].flags |= 1;"],
  ["saveload", "saveload_scan_saves", "saveload_entries[0].level_time = 0.0f;", "saveload_entries[0].level_time = 1.0f;"],
  ["saveload", "saveload_update_scrollbar", "if (saveload_num_saves <= page) {", "if (saveload_num_saves < page) {"],
  ["saveload", "saveload_load_thumbnail", "strcpy(saveload_name_input, e->name);", "strcpy(saveload_name_input, e->filename);"],
  ["saveload", "saveload_leave", "if (saveload_flags & 1)", "if (saveload_flags & 2)"],
  ["saveload", "saveload_mouse_in_panel", "return true;", "return x < 500;"],
  ["saveload", "saveload_frame", "saveload_drag_scrollbar();", "saveload_hover_thumbnail();"],
  ["saveload", "saveload_update_select_button", "saveload_buttons[15].flags &= ~4;", "saveload_buttons[15].flags &= ~2;"],
  ["saveload", "saveload_update_delete_button", "(index == 0 && saveload_entries[0].level == -1)", "(index == 1 && saveload_entries[0].level == -1)"],
  ["saveload", "saveload_handle_input", "saveload_button_timer.SetTimeout(500);", "saveload_button_timer.SetTimeout(501);"],
  ["saveload", "saveload_page_up", "if (saveload_scroll_pos >= 0) {", "if (saveload_scroll_pos > 0) {"],
  ["saveload", "saveload_page_down", "pos += page;", "pos += page + 1;"],
  ["saveload", "saveload_close", "interface_set_screen(14, 0);", "interface_set_screen(13, 0);"],
  ["saveload", "saveload_save_or_load", "hud_show_message(XSTR(\"Game Saved\", 714));", "hud_show_message(XSTR(\"Game Saved\", 713));"],
  ["saveload", "saveload_try_save", "if (reason > 0 && reason <= 3)", "if (reason > 0 && reason <= 2)"],
  ["saveload", "saveload_load_selected", "savegame_state.set_pending_load(e->filename, 0);", "savegame_state.set_pending_load(e->filename, 1);"],
  ["saveload", "saveload_confirm_overwrite", "-1, -1, 2, buttons,", "-1, -2, 2, buttons,"],
  ["saveload", "saveload_confirm_overwrite_cb", "if (button == 0) {", "if (button <= 0) {"],
  ["saveload", "saveload_button_action", "game_play_sound(0x28, 1.0f, 0, 0, 0);", "game_play_sound(0x29, 1.0f, 0, 0, 0);"],
  ["saveload", "saveload_scroll_up", "saveload_scroll_pos--;", "saveload_scroll_pos -= 2;"],
  ["saveload", "saveload_scroll_down", "saveload_scroll_pos++;", "saveload_scroll_pos += 2;"],
  ["saveload", "saveload_confirm_delete", "saveload_delete_save, 0);", "saveload_delete_save, 1);"],
  ["saveload", "saveload_update_buttons", "saveload_button_timer.SetTimeout(100);", "saveload_button_timer.SetTimeout(101);"],
  ["saveload", "saveload_hover_thumbnail", "saveload_load_thumbnail(saveload_hover_row);", "saveload_load_thumbnail(saveload_hover_row + 1);"],
  ["saveload", "saveload_drag_scrollbar", "pos = pos > 0 ? pos : 0;", "pos = pos > 1 ? pos : 1;"],
  ["saveload", "saveload_draw", "if (b->flags & 3)", "if (b->flags & 1)"],
  ["saveload", "saveload_draw_list", "y += font_h;", "y += font_h + 1;"],
  ["saveload", "saveload_format_level_name", "buf[n] = 0;", "buf[n > 0 ? n - 1 : 0] = 0;"],
  ["saveload", "saveload_draw_info", "hour -= 12;", "hour -= 11;"],
  ["saveload", "saveload_draw_thumbnail", "0, 0, SAVELOAD_THUMB_W, SAVELOAD_THUMB_H, gr_bitmap_wrap_mode);", "0, 1, SAVELOAD_THUMB_W, SAVELOAD_THUMB_H, gr_bitmap_wrap_mode);"],
  ["saveload", "saveload_draw_scrollbar", "tiles = saveload_thumb_h / saveload_thumb_bm_h;", "tiles = saveload_thumb_h / saveload_thumb_bm_h + 1;"],
  ["saveload", "saveload_capture_thumbnail", "unsigned short g = src[1] >> 2;", "unsigned short g = src[1] >> 3;"],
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
const lib = join(out, "libsaveload.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "saveload", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "saveload", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_SAVELOAD"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_saveload.cpp"), join(out, "rust_saveload.o"));
// Every function the glue defines except the shims (saveload_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("saveload_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "saveload", "difftest.cpp"), join(out, "difftest.o"));

function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, f]) => compile(f, join(out, `unit-${k}${tag}.o`)));
  const objs = [...unitObjs, glueObj, testObj];
  const exe = join(out, `saveload-difftest${tag}.exe`);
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

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(units, "");
  console.log(`built ${exe} (${stubs.length} stubs${args.includes("--stubs") ? `: ${stubs.join(" ")}` : ""})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "360000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[1] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[1]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, `mutant-${m[0]}.cpp`);
  writeFileSync(file, mutate(readFileSync(units[m[0]], "utf8"), m));
  const { exe } = build({ ...units, [m[0]]: file }, "-mutant");
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "36000" : "360000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("saveload difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
