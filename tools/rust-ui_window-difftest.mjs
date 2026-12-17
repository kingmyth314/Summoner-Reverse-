// The differential test of the Rust port's ui_window module (2026-12-17, round 8; src/rust/notes/ui_window.md): the 38
// ported functions of vsdk/window.cpp (17 ui_window members) and game/new_pickup.cpp (the pickup screen, 21 functions)
// on random states, the C++ reference body against the Rust export, with stand-ins that log every call into other C++
// and answer from a hash of the case and the call's place. See src/rust/pathfinding/src/ui_window/difftest.cpp. No game
// files. Made from tools/rust-ui_screens-difftest.mjs (round 6).
//
//   node tools/rust-ui_window-difftest.mjs [--cases N (380000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit holding NAME is copied into the build folder with one deliberate
// one-line change in function NAME (the table below; never in the source tree), and the test must report differences
// for that function. --mutate all runs every mutant in turn (38,000 cases each) and prints one line per mutant; exit
// code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/ui_window/difftest_root.rs). The units are
// compiled with RUST_UI_WINDOW (their bodies become ui_window_win_cpp::cpp_<name> / cpp_<name>), the glue
// modern/rust_ui_window.cpp with UI_WINDOW_DIFFTEST: its public names then run the C++ bodies (the reference), and its
// shims (ui_window_cb_*) serve the Rust. Game functions nothing here calls are generated as stubs (named by a first
// link). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output:
// build/ui_window-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "ui_window-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = { window: join(src, "vsdk", "window.cpp"), pickup: join(src, "game", "new_pickup.cpp") };

// One deliberate change per tested function: [unit, function, text in its body, replacement]. Applied to the first
// match after the function's definition line.
const MUTANTS = [
  ["window", "clear_bitmaps", "background_bm = -1;", "background_bm = -2;"],
  ["window", "handle_arrow_key", "d = g->y - y;", "d = g->y - y + 1;"],
  ["window", "nav_up", "first_gadget->find_nearest_up(px, y + h - 1);", "first_gadget->find_nearest_up(px, y + h);"],
  ["window", "nav_down", "first_gadget->find_nearest_down(px, y);", "first_gadget->find_nearest_down(px, y + 1);"],
  ["window", "nav_left", "first_gadget->find_nearest_left(x + w - 1, py);", "first_gadget->find_nearest_left(x + w, py);"],
  ["window", "nav_right", "first_gadget->find_nearest_right(x, py);", "first_gadget->find_nearest_right(x + 1, py);"],
  ["window", "send_event", "value = id;", "value = id + 1;"],
  ["window", "init", "flags &= ~UI_WINDOW_MODELESS;", "flags &= ~UI_WINDOW_ALLOW_WRAP;"],
  ["window", "dtor", "flags |= UI_WINDOW_DESTROY;", "flags |= 0x40000000;"],
  ["window", "get_flags", "return flags;", "return flags | 1;"],
  ["window", "contains_point", "dx < w && dy < h", "dx <= w && dy < h"],
  ["window", "gadget_at", "found = hit;", "found = g;"],
  ["window", "draw", "gr_rect(x + 3, y + 3, w - 6, h - 6", "gr_rect(x + 3, y + 3, w - 5, h - 6"],
  ["window", "process", "ui_right_double_clicked = false;", "ui_right_double_clicked = true;"],
  ["window", "get_mask_pixel", "return mask_data[dy * w + dx];", "return mask_data[dy * w + dx] + 1;"],
  ["window", "is_hidden", "(win->flags & UI_WINDOW_MODAL)", "(win->flags & UI_WINDOW_MODELESS)"],
  ["window", "is_disabled", "if (group != ui_group_depth)", "if (group > ui_group_depth)"],
  ["pickup", "pickup_load_bitmaps", "b->h = (int)(b->h * scale + 0.5f);", "b->h = (int)(b->h * scale + 0.75f);"],
  ["pickup", "pickup_init", "pickup_flags |= 2;", "pickup_flags |= 4;"],
  ["pickup", "pickup_thumb_height", "h = pickup_thumb_bm_h;", "h = pickup_thumb_bm_h + 1;"],
  ["pickup", "pickup_update_scrollbar", "pickup_buttons[5].flags &= ~4;", "pickup_buttons[4].flags &= ~4;"],
  ["pickup", "pickup_leave", "if (pickup_flags & 1)", "if (pickup_flags & 3)"],
  ["pickup", "pickup_frame", "if (!(player_input[0] & 0x10))", "if (!(player_input[0] & 0x20))"],
  ["pickup", "pickup_handle_click", "pickup_button_timer.SetTimeout(500);", "pickup_button_timer.SetTimeout(501);"],
  // (round 8: "(pos <= 0) - 1" -> "(pos < 0) - 1" is equivalent: at 0 both clear the position; replaced)
  ["pickup", "pickup_page_up", "if (pickup_scroll_pos > 0) {", "if (pickup_scroll_pos > 1) {"],
  ["pickup", "pickup_page_down", "pickup_scroll_pos += pickup_page_size[resolution_index];", "pickup_scroll_pos += pickup_page_size[resolution_index] - 1;"],
  ["pickup", "pickup_take_selected", "picked += items[i]->count;", "picked += items[i]->count + 1;"],
  ["pickup", "pickup_close", "pickup_flags &= ~2;", "pickup_flags &= ~3;"],
  ["pickup", "pickup_button_action", "game_play_sound(0x25", "game_play_sound(0x26"],
  ["pickup", "pickup_scroll_up", "pickup_scroll_pos--;", "pickup_scroll_pos -= 2;"],
  ["pickup", "pickup_scroll_down", "pickup_scroll_pos++;", "pickup_scroll_pos += 2;"],
  ["pickup", "pickup_update_buttons", "pickup_button_timer.SetTimeout(100);", "pickup_button_timer.SetTimeout(101);"],
  ["pickup", "pickup_list_handle_click", "game_play_sound(0x27", "game_play_sound(0x28"],
  ["pickup", "pickup_drag_scrollbar", "* pickup_container->num_items + 0.5f);", "* pickup_container->num_items + 0.25f);"],
  ["pickup", "pickup_draw", "if (b->flags & 3)", "if (b->flags & 1)"],
  ["pickup", "pickup_draw_scrollbar", "pickup_thumb_y - pickup_thumb_bm_h + pickup_thumb_h,", "pickup_thumb_y - pickup_thumb_bm_h + pickup_thumb_h + 1,"],
  ["pickup", "pickup_draw_item_list", "y += fh;", "y += fh + 1;"],
  ["pickup", "pickup_mouse_in_panel", "pickup_buttons[0].w, pickup_buttons[0].h);", "pickup_buttons[0].h, pickup_buttons[0].w);"],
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
const lib = join(out, "libui_window.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ui_window", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "ui_window", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_UI_WINDOW"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_ui_window.cpp"), join(out, "rust_ui_window.o"), ["-DUI_WINDOW_DIFFTEST"]);
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "ui_window", "difftest.cpp"), join(out, "difftest.o"));

function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, f]) => compile(f, join(out, `unit-${k}${tag}.o`)));
  const objs = [...unitObjs, glueObj, testObj];
  const exe = join(out, `ui_window-difftest${tag}.exe`);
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
  const r = spawnSync(exe, [opt("--cases", "380000"), opt("--seed", "1")], { stdio: "inherit" });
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
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "38000" : "380000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("ui_window difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
