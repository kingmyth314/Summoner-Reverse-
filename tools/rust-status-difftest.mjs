// The differential test of the Rust port's status module (2026-12-17, round 8; src/rust/notes/status.md): all 52
// functions of game/new_status.cpp (the status screen, screen 2) on random states, the C++ reference body against the
// Rust export, with stand-ins that log every call into other C++ and answer from a hash of the case and the call's
// place. See src/rust/pathfinding/src/status/difftest.cpp. No game files. Made from tools/rust-ui_screens-difftest.mjs
// (round 6).
//
//   node tools/rust-status-difftest.mjs [--cases N (520000)] [--seed S (1)] [--no-run] [--stubs] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change in
// function NAME (the table below; never in the source tree), and the test must report differences for that function.
// --mutate all runs every mutant in turn (52,000 cases each) and prints one line per mutant; exit code 0 only if every
// mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/status/difftest_root.rs). The unit is compiled
// with RUST_STATUS (its bodies become cpp_<name>), the glue modern/rust_status.cpp for the Rust's shims; the glue
// object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own public names,
// which call the C++ bodies, win. Game functions nothing here calls are generated as stubs (named by a first link;
// --stubs lists them). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output:
// build/status-difftest. Exit code: the test's (0 = no difference). It links an exe: run it through the build lock.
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
const out = join(repo, "build", "status-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = { status: join(src, "game", "new_status.cpp") };

// One deliberate change per tested function: [unit, function, text in its body, replacement]. Applied to the first
// match after the function's definition line.
const MUTANTS = [
  ["status", "status_cameras_parse_table", "\"status_cameras.tbl\"", "\"status_camera.tbl\""],
  ["status", "status_load_bitmaps", "status_thumb_bm_h = (int)(status_thumb_bm_h * scale);", "status_thumb_bm_h = (int)(status_thumb_bm_h * scale + 0.5f);"],
  ["status", "status_init", "status_pressed_button = -1;", "status_pressed_button = -2;"],
  ["status", "status_update_species_tab", "status_buttons[3].flags |= 1;", "status_buttons[2].flags |= 1;"],
  ["status", "status_update_member_buttons", "if (count > 1 && ", "if (count > 2 && "],
  ["status", "status_build_skill_list", "e->base_level = (int)(base * 0.1f + 0.5f);", "e->base_level = (int)(base * 0.1f + 0.4f);"],
  ["status", "status_update_scrollbar", "if (count <= page) {", "if (count < page) {"],
  ["status", "status_leave", "if (status_flags & 4)", "if (status_flags & 8)"],
  ["status", "status_mouse_in_panel", "return true;", "return x < 500;"],
  ["status", "status_apply_skill_points", "status_character->skill[e->skill] += e->pending * 10;", "status_character->skill[e->skill] += e->pending * 9;"],
  ["status", "status_cancel_skill_points", "status_skill_entries[i].pending = 0;", "status_skill_entries[i].pending = 1;"],
  ["status", "status_frame", "key = status_chain_popup_frame(key);", "key = status_ai_popup_frame(key);"],
  ["status", "status_handle_click", "status_confirm_skills(10);", "status_confirm_skills(11);"],
  ["status", "status_get_skill_points", "player->skill_points > 0;", "player->skill_points >= 0;"],
  ["status", "status_confirm_skills", "status_pending_screen = screen;", "status_pending_screen = screen + 1;"],
  ["status", "status_goto_pending_screen", "page[0] = 0;", "page[0] = 1;"],
  ["status", "status_confirm_skills_cb", "if (button == 1)", "if (button == 0)"],
  ["status", "status_page_up", "if (status_scroll_pos > 0) {", "if (status_scroll_pos > 1) {"],
  ["status", "status_page_down", "pos += status_page_size[resolution_index];", "pos += status_page_size[resolution_index] + 1;"],
  ["status", "status_button_action", "game_play_sound(0x28, 1.0f, 0, 0, 0);", "game_play_sound(0x29, 1.0f, 0, 0, 0);"],
  ["status", "status_confirm_inventory", "status_confirm_skills(1);", "status_confirm_skills(2);"],
  ["status", "status_goto_shop_or_inventory", "status_confirm_skills(10);", "status_confirm_skills(11);"],
  ["status", "status_confirm_skills_switch_member", "status_confirm_skills_b_cb2, 0);", "status_confirm_skills_b_cb2, 2);"],
  ["status", "status_show_prev_member", "statscreen_show_prev_member(1);", "statscreen_show_prev_member(0);"],
  ["status", "status_confirm_skills_b_cb", "if (button == 0)", "if (button == 1)"],
  ["status", "status_show_next_member", "statscreen_show_next_member(1);", "statscreen_show_next_member(0);"],
  ["status", "status_confirm_skills_b_cb2", "if (button == 0)", "if (button <= 0)"],
  ["status", "status_scroll_up", "status_scroll_pos--;", "status_scroll_pos -= 2;"],
  ["status", "status_scroll_down", "status_scroll_pos++;", "status_scroll_pos += 2;"],
  ["status", "status_ai_popup_show", "6, names, 0, 0, 0);", "6, names, 0, 0, 1);"],
  ["status", "status_confirm_close", "status_confirm_skills(0);", "status_confirm_skills(1);"],
  ["status", "status_show_skill_tooltip", "int w = status_skill_row_right[resolution_index];", "int w = status_skill_row_right[resolution_index] + 1;"],
  ["status", "status_update_buttons", "status_button_timer.SetTimeout(100);", "status_button_timer.SetTimeout(101);"],
  ["status", "status_drag_scrollbar", "pos = pos > 0 ? pos : 0;", "pos = pos > 1 ? pos : 1;"],
  ["status", "status_ai_popup_frame", "AI_M(status_character)->set_18(choice);", "AI_M(status_character)->set_18(choice + 1);"],
  ["status", "status_handle_skill_buttons", "game_play_sound(0x23, 1.0f, 0, 0, 0);", "game_play_sound(0x24, 1.0f, 0, 0, 0);"],
  ["status", "status_skill_increment", "* 10.0f + 0.5f)) {", "* 10.0f + 10.5f)) {"],
  ["status", "status_skill_decrement", "player->skill_points++;", "player->skill_points += 2;"],
  ["status", "status_chain_popup_frame", "character_set_chain_skill(player, choice,", "character_set_chain_skill(player, choice + 1,"],
  ["status", "status_draw", "ui_choice_popup_draw();", "ui_choice_popup_draw(); ui_choice_popup_draw();"],
  ["status", "status_draw_model", "gr_setup_3d(&view_orient, &view_pos, 60.0f, 1, 1);", "gr_setup_3d(&view_orient, &view_pos, 61.0f, 1, 1);"],
  ["status", "status_model_view_begin", "gr_screen.offset_x += status_model_offset[resolution_index][0];", "gr_screen.offset_x += status_model_offset[resolution_index][0] + 1;"],
  ["status", "status_model_view_end", "gr_screen.offset_y = status_saved_gr_offset_y;", "gr_screen.offset_y = status_saved_gr_offset_x;"],
  ["status", "status_draw_level", "xp_next = 0;", "xp_next = 1;"],
  ["status", "status_draw_stats", "ap_frac = (float)status_character->ap / max_ap;", "ap_frac = (float)status_character->ap / (max_ap + 1);"],
  ["status", "status_draw_skills", "sprintf(buf, \"%d\", e->pending + e->level);", "sprintf(buf, \"%d\", e->pending + e->base_level);"],
  ["status", "status_draw_scrollbar", "tiles = status_thumb_h / status_thumb_bm_h;", "tiles = status_thumb_h / status_thumb_bm_h + 1;"],
  ["status", "status_draw_skill_points", "- w / 2;", "- w / 3;"],
  ["status", "status_draw_resistances", "status_character->level * 0.02f", "status_character->level * 0.03f"],
  ["status", "status_draw_status_effects", "case 15:", "case 16:"],
  ["status", "status_draw_combat_style", "gr_set_color_ptr(&ui_color_text);", "gr_set_color_ptr(&ui_color_red);"],
  ["status", "status_refresh_for_character", "status_update_species_tab();", "status_update_member_buttons();"],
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
const lib = join(out, "libstatus.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "status", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "status", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_STATUS"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_status.cpp"), join(out, "rust_status.o"));
// Every function the glue defines except the shims (status_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("status_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "status", "difftest.cpp"), join(out, "difftest.o"));

function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, f]) => compile(f, join(out, `unit-${k}${tag}.o`)));
  const objs = [...unitObjs, glueObj, testObj];
  const exe = join(out, `status-difftest${tag}.exe`);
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
  const r = spawnSync(exe, [opt("--cases", "520000"), opt("--seed", "1")], { stdio: "inherit" });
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
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "52000" : "520000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("status difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
