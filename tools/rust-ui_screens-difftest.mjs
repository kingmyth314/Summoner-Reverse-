// The differential test of the Rust port's ui_screens module (2026-12-16, round 6; src/rust/notes/ui_screens.md): all
// 28 functions of game/new_playmenu.cpp (the play menu, screen 9) and game/new_help.cpp (the help pages, screen 22) on
// random states, the C++ reference body against the Rust export, with stand-ins that log every call into other C++
// and answer from a hash of the case and the call's place. See src/rust/pathfinding/src/ui_screens/difftest.cpp. No
// game files. Made from tools/rust-mainmenu-difftest.mjs (round 5).
//
//   node tools/rust-ui_screens-difftest.mjs [--cases N (280000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit holding NAME is copied into the build folder with one deliberate
// one-line change in function NAME (the table below; never in the source tree), and the test must report differences
// for that function. --mutate all runs every mutant in turn (28,000 cases each) and prints one line per mutant; exit
// code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/ui_screens/difftest_root.rs). The units are
// compiled with RUST_UI_SCREENS (their bodies become cpp_<name>), the glue modern/rust_ui_screens.cpp for the Rust's
// shims; the glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own
// public names, which call the C++ bodies, win. Game functions nothing here calls are generated as stubs (named by a
// first link). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output:
// build/ui_screens-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "ui_screens-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = { playmenu: join(src, "game", "new_playmenu.cpp"), help: join(src, "game", "new_help.cpp") };

// One deliberate change per tested function: [unit, function, text in its body, replacement]. Applied to the first
// match after the function's definition line.
const MUTANTS = [
  ["playmenu", "playmenu_load_bitmaps", "b->h = (int)(b->h * scale + 0.5f);", "b->h = (int)(b->h * scale + 0.75f);"],
  ["playmenu", "playmenu_init", "playmenu_buttons[4].flags |= 4;", "playmenu_buttons[5].flags |= 4;"],
  ["playmenu", "playmenu_leave", "if (playmenu_flags & 1)", "if (playmenu_flags & 2)"],
  ["playmenu", "playmenu_frame", "if (player_input[0] & 0x10)", "if (player_input[0] & 0x20)"],
  ["playmenu", "playmenu_handle_click", "if (i >= 2 && i <= 4)", "if (i >= 2 && i <= 5)"],
  ["playmenu", "playmenu_update_buttons", "b = &playmenu_buttons[playmenu_pressed_button + 1];", "b = &playmenu_buttons[playmenu_pressed_button];"],
  ["playmenu", "playmenu_button_action", "game_play_sound(0x24, 1.0f", "game_play_sound(0x23, 1.0f"],
  ["playmenu", "playmenu_confirm_new_game", "localize_strings[756]", "localize_strings[757]"],
  ["playmenu", "mainmenu_confirm_new_game_cb", "game_flags |= 0x8000;", "game_flags |= 0x4000;"],
  ["playmenu", "playmenu_open_save", "localize_strings[660]", "localize_strings[661]"],
  ["playmenu", "open_saveload_screen", "save[0] = false;", "save[0] = true;"],
  ["playmenu", "playmenu_confirm_quit", "-1, -1, 2, buttons, mainmenu_confirm_quit_cb, 0);", "-1, -1, 2, buttons, mainmenu_confirm_quit_cb, 1);"],
  ["playmenu", "mainmenu_confirm_quit_cb", "if (button == 0)", "if (button != 1)"],
  ["playmenu", "playmenu_draw", "gr_set_color(255, 255, 255, 255);", "gr_set_color(255, 255, 254, 255);"],
  ["playmenu", "playmenu_mouse_in_panel", "playmenu_buttons[0].w, playmenu_buttons[0].h);", "playmenu_buttons[0].h, playmenu_buttons[0].w);"],
  ["playmenu", "game_abandon_to_menu", "mp_player_disconnected(2, 0);", "mp_player_disconnected(1, 0);"],
  ["help", "help_draw_page_mouse", "y += fh * 2;\r\n    gr_set_color_ptr(&ui_color_white);", "y += fh * 2 + 1;\r\n    gr_set_color_ptr(&ui_color_white);"],
  ["help", "help_draw_page_keyboard1", "y += fh + 2;", "y += fh + 3;"],
  ["help", "help_draw_page_keyboard2", "gr_set_color_ptr(&ui_color_green);", "gr_set_color_ptr(&ui_color_white);"],
  ["help", "help_draw_page_automap", "XSTR(\"Automap Controls\", 910)", "XSTR(\"Automap Controls\", 909)"],
  ["help", "help_reset_page", "help_page = 0;", "help_page = 1;"],
  ["help", "help_init", "help_paused_game = 2;", "help_paused_game = 3;"],
  ["help", "help_leave", "if (help_paused_game & 1)", "if (help_paused_game & 3)"],
  ["help", "help_mouse_in_panel", "return true;", "return x < 500;"],
  ["help", "help_frame", "if (dz < 0) {", "if (dz < -1) {"],
  ["help", "help_prev_page", "help_page = 3;", "help_page = 2;"],
  ["help", "help_next_page", "if (help_page == 4)", "if (help_page >= 3)"],
  ["help", "help_draw", "y + fh + 2, page_text", "y + fh + 1, page_text"],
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
const lib = join(out, "libui_screens.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ui_screens", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "ui_screens", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_UI_SCREENS"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_ui_screens.cpp"), join(out, "rust_ui_screens.o"));
// Every function the glue defines except the shims (ui_screens_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("ui_screens_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "ui_screens", "difftest.cpp"), join(out, "difftest.o"));

function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, f]) => compile(f, join(out, `unit-${k}${tag}.o`)));
  const objs = [...unitObjs, glueObj, testObj];
  const exe = join(out, `ui_screens-difftest${tag}.exe`);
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
  const r = spawnSync(exe, [opt("--cases", "280000"), opt("--seed", "1")], { stdio: "inherit" });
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
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "28000" : "280000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("ui_screens difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
