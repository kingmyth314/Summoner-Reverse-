// The differential test of the Rust port's side_screens module (2026-12-17, round 9; src/rust/notes/side_screens.md):
// the 70 ported functions of game/new_journal.cpp, new_assess.cpp, new_tutorial.cpp and new_credits.cpp (the journal,
// assess, tutorial and credits screens) on random states, the C++ reference body against the Rust export, with
// stand-ins that log every call into other C++ and answer from a hash of the case and the call's place. See
// src/rust/pathfinding/src/side_screens/difftest.cpp. No game files. Made from tools/rust-status-difftest.mjs (round 8).
//
//   node tools/rust-side_screens-difftest.mjs [--cases N (700000)] [--seed S (1)] [--no-run] [--stubs] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change in
// function NAME (the table below; never in the source tree), and the test must report differences for that function.
// --mutate all runs every mutant in turn (70,000 cases each) and prints one line per mutant; exit code 0 only if every
// mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/side_screens/difftest_root.rs). The units are
// compiled with RUST_SIDE_SCREENS (their bodies become cpp_<name>), the glue modern/rust_side_screens.cpp for the Rust's
// shims; the glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own
// public names, which call the C++ bodies, win. Game functions and data nothing here defines are generated as stubs
// (named by a first link; --stubs lists them; data stubs are 64 KiB of zeros the test fills). Needs CLANG_DIR
// (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/side_screens-difftest. Exit code: the
// test's (0 = no difference). It links an exe: run it through the build lock.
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
const out = join(repo, "build", "side_screens-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = {
  journal: join(src, "game", "new_journal.cpp"),
  assess: join(src, "game", "new_assess.cpp"),
  tutorial: join(src, "game", "new_tutorial.cpp"),
  credits: join(src, "game", "new_credits.cpp"),
};

// One deliberate change per tested function: [unit, function, text in its body, replacement]. Applied to the first
// match after the function's definition line.
const MUTANTS = [
  ["journal","journal_load_bitmaps","journal_scrollbar_bm_h = (int)(journal_scrollbar_bm_h * scale);","journal_scrollbar_bm_h = (int)(journal_scrollbar_bm_h * scale + 0.5f);"],
  ["journal","journal_init","journal_leave_flags = 6;","journal_leave_flags = 7;"],
  ["journal","journal_update_list_scrollbar","if (count <= page) {","if (count < page) {"],
  ["journal","journal_select_quest","16, 0, -1) + 2;","16, 0, -1) + 3;"],
  ["journal","journal_update_desc_scrollbar","journal_buttons[13].flags |= 4;","journal_buttons[12].flags |= 4;"],
  ["journal","journal_leave","if (journal_leave_flags & 4)","if (journal_leave_flags & 8)"],
  ["journal","journal_mouse_in_panel","return true;","return x < 500;"],
  ["journal","journal_frame","journal_drag_scrollbar();","journal_update_buttons();"],
  ["journal","journal_handle_click","interface_set_screen(2, 0);","interface_set_screen(3, 0);"],
  ["journal","journal_get_quest","if (n == 0)","if (n == 1)"],
  ["journal","journal_list_page_up","if (journal_list_scroll_pos[list] > 0) {","if (journal_list_scroll_pos[list] > 1) {"],
  ["journal","journal_list_page_down","journal_list_scroll_pos[list] += journal_list_page[resolution_index];","journal_list_scroll_pos[list] += journal_list_page[resolution_index] + 1;"],
  ["journal","journal_desc_page_up","if (journal_desc_first_line > 0) {","if (journal_desc_first_line > 1) {"],
  ["journal","journal_desc_page_down","int line = first + page;","int line = first + page + 1;"],
  ["journal","journal_button_action","journal_list_scroll_down(1);","journal_list_scroll_down(0);"],
  ["journal","journal_goto_shop_or_status","interface_set_screen(7, 0);","interface_set_screen(8, 0);"],
  ["journal","journal_goto_inventory","page[0] = 0;","page[0] = 1;"],
  ["journal","journal_list_scroll_up","journal_list_scroll_pos[list]--;","journal_list_scroll_pos[list] -= 2;"],
  ["journal","journal_list_scroll_down","journal_list_scroll_pos[list]++;","journal_list_scroll_pos[list] += 2;"],
  ["journal","journal_desc_scroll_up","journal_desc_first_line--;","journal_desc_first_line -= 2;"],
  ["journal","journal_desc_scroll_down","journal_desc_first_line++;","journal_desc_first_line += 2;"],
  ["journal","journal_update_buttons","journal_repeat_timer.SetTimeout(100);","journal_repeat_timer.SetTimeout(101);"],
  ["journal","journal_drag_scrollbar","line = line > 0 ? line : 0;","line = line > 1 ? line : 1;"],
  ["journal","journal_draw","journal_draw_desc_scrollbar();",";"],
  ["journal","journal_draw_quest_list","pos.pos[list][1] += font_h;","pos.pos[list][1] += font_h + 1;"],
  ["journal","journal_draw_description","y += font_h;","y += font_h + 1;"],
  ["journal","journal_draw_list_scrollbar","tiles = journal_list_scrollbar_size[list][1] / journal_scrollbar_bm_h;","tiles = journal_list_scrollbar_size[list][1] / journal_scrollbar_bm_h + 1;"],
  ["journal","journal_draw_desc_scrollbar","tiles = journal_desc_scrollbar_h / journal_scrollbar_bm_h;","tiles = journal_desc_scrollbar_h / journal_scrollbar_bm_h + 1;"],
  ["assess","assess_load_bitmaps","assess_scrollbar_bm_h = (int)(assess_scrollbar_bm_h * scale);","assess_scrollbar_bm_h = (int)(assess_scrollbar_bm_h * scale + 0.5f);"],
  ["assess","assess_init","assess_pressed_button = -1;","assess_pressed_button = -2;"],
  ["assess","assess_format_info","if (r == 2)","if (r == 1)"],
  ["assess","assess_update_scrollbar","if (assess_line_count <= page) {","if (assess_line_count < page) {"],
  ["assess","assess_leave","if (assess_paused_game & 1)","if (assess_paused_game & 2)"],
  ["assess","assess_frame","assess_drag_scrollbar();","assess_update_buttons();"],
  ["assess","assess_handle_click","assess_repeat_timer.SetTimeout(500);","assess_repeat_timer.SetTimeout(501);"],
  ["assess","assess_page_up","if (assess_scroll_pos > 0) {","if (assess_scroll_pos > 1) {"],
  ["assess","assess_page_down","pos += page;","pos += page + 1;"],
  ["assess","assess_button_action","game_play_sound(0x24, 1.0f, 0, 0, 0);","game_play_sound(0x23, 1.0f, 0, 0, 0);"],
  ["assess","assess_scroll_up","assess_scroll_pos--;","assess_scroll_pos -= 2;"],
  ["assess","assess_scroll_down","assess_scroll_pos++;","assess_scroll_pos += 2;"],
  ["assess","assess_update_buttons","assess_repeat_timer.SetTimeout(100);","assess_repeat_timer.SetTimeout(101);"],
  ["assess","assess_drag_scrollbar","pos = max(pos, 0);","pos = max(pos, 1);"],
  ["assess","assess_draw","assess_draw_scrollbar();",";"],
  ["assess","assess_draw_text","gr_string(0, y, assess_text","gr_string(1, y, assess_text"],
  ["assess","assess_draw_scrollbar","int n = assess_scrollbar_h / assess_scrollbar_bm_h;","int n = assess_scrollbar_h / assess_scrollbar_bm_h + 1;"],
  ["assess","assess_mouse_in_panel","assess_buttons[0].w, assess_buttons[0].h);","assess_buttons[0].w + 1, assess_buttons[0].h);"],
  ["tutorial","cmd_Ignore_tutorial","Ignore_tutorial ^= 1;","Ignore_tutorial = 1;"],
  ["tutorial","tutorial_cond_basic_controls","!(level_session_time < 0.5f)","!(level_session_time < 0.6f)"],
  ["tutorial","tutorial_cond_combat_part1","\"Orenian Scout#$npc002\", 5.0f)","\"Orenian Scout#$npc002\", 6.0f)"],
  ["tutorial","tutorial_cond_combat_part2","savegame_state.two_stage_set(true, flag2, l);","savegame_state.two_stage_set(false, flag2, l);"],
  ["tutorial","tutorial_cond_sewer_flece","if (level_session_time < 0.5f)","if (level_session_time <= 0.5f)"],
  ["tutorial","tutorial_cond_ring","\"got_ring_of_darkness\")) {","\"got_ring_of_light\")) {"],
  ["tutorial","tutorial_reset","tutorial_current = 0;","tutorial_current = tutorial_entries;"],
  ["tutorial","tutorial_show","tutorial_page = 0;","tutorial_page = 1;"],
  ["tutorial","tutorial_close","if (!tutorial_was_paused)","if (tutorial_was_paused)"],
  ["tutorial","tutorial_layout","*w = tutorial_current->w;","*w = tutorial_current->w + 1;"],
  ["tutorial","tutorial_ok_hit_test","return point_in_rect(game_mouse_x, game_mouse_y, x, y, w, h);","return point_in_rect(game_mouse_x, game_mouse_y, x, y, w, h + 1);"],
  ["tutorial","tutorial_frame","sound_play_2d(0x23, 1.0f);","sound_play_2d(0x22, 1.0f);"],
  ["tutorial","tutorial_draw","gr_set_color(220, 220, 220, 220);","gr_set_color(220, 220, 220, 221);"],
  ["tutorial","tutorial_is_active","return tutorial_current != 0;","return tutorial_current == 0;"],
  ["tutorial","tutorial_mouse_in_panel","return tutorial_current != 0;","return tutorial_current == 0;"],
  ["credits","credits_init","+ 10.0f;","+ 11.0f;"],
  ["credits","credits_exit","gameseq_set_state(1);","gameseq_set_state(2);"],
  ["credits","credits_get_line_size","gr_get_string_size(w, h, s + 1, -1, -1);","gr_get_string_size(w, h, s + 2, -1, -1);"],
  ["credits","credits_leave","gr_fade_in(0);","gr_fade_in(1);"],
  ["credits","credits_mouse_in_panel","return true;","return x < 500;"],
  ["credits","credits_frame","scale = 1.25f;","scale = 1.5f;"],
  ["credits","credits_finish","credits_timer.SetTimeout(800);","credits_timer.SetTimeout(801);"],
  ["credits","credits_draw","if (!credits_timer.valid() && y < -20)","if (!credits_timer.valid() && y < -19)"],
  ["credits","credits_draw_lines","if (y > -20)","if (y > -19)"],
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
const lib = join(out, "libside_screens.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "side_screens", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "side_screens", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_SIDE_SCREENS"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_side_screens.cpp"), join(out, "rust_side_screens.o"));
// Every function the glue defines except the shims (side_screens_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("side_screens_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "side_screens", "difftest.cpp"), join(out, "difftest.o"));

function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, f]) => compile(f, join(out, `unit-${k}${tag}.o`)));
  const objs = [...unitObjs, glueObj, testObj];
  const exe = join(out, `side_screens-difftest${tag}.exe`);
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
  const r = spawnSync(exe, [opt("--cases", "700000"), opt("--seed", "1")], { stdio: "inherit" });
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
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "70000" : "700000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("side_screens difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
