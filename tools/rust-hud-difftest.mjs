// The differential test of the Rust port's hud module (2026-12-17, round 8; src/rust/notes/hud.md): all 61 functions of
// game/new_hud.cpp (screen 0, the in-game HUD) on random states and a small random world, the C++ reference body against
// the Rust export, with stand-ins that log every call into other C++ and answer from a hash of the case and the call's
// place. See src/rust/pathfinding/src/hud/difftest.cpp. No game files. Made from tools/rust-ui_screens-difftest.mjs.
//
//   node tools/rust-hud-difftest.mjs [--cases N (610000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change in
// function NAME (the table below; never in the source tree), and the test must report differences for that function.
// --mutate all runs every mutant in turn (61,000 cases each) and prints one line per mutant; exit code 0 only if every
// mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/hud/difftest_root.rs). The unit is compiled with
// RUST_HUD (its bodies become cpp_<name>), the glue modern/rust_hud.cpp for the Rust's shims; the glue object's functions
// other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own public names, which call the C++
// bodies, win. Game functions nothing here defines are generated as stubs (named by a first link; class constructors
// among them do nothing). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output:
// build/hud-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "hud-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = { hud: join(src, "game", "new_hud.cpp") };

// One deliberate change per tested function: [unit, function, text in its body, replacement]. Applied to the first
// match after the function's definition line.
const MUTANTS = [
  ["hud", "hud_load_bitmaps", "b->h = (int)(b->h * scale + 0.5f);", "b->h = (int)(b->h * scale + 0.75f);"],
  ["hud", "hud_init", "hud_hot_button_used = -1;", "hud_hot_button_used = -2;"],
  ["hud", "hud_leave", "{\n}", "{ hud_mouse_mode = 3; }"],
  ["hud", "hud_frame", "if (i == 4 || i == 9 || i == 13)", "if (i == 4 || i == 9 || i == 12)"],
  ["hud", "hud_update_portraits", "if (species >= 0 && species <= 3)", "if (species >= 0 && species <= 2)"],
  ["hud", "hud_portrait_set_state", "s->timer.SetTimeout(250);", "s->timer.SetTimeout(251);"],
  ["hud", "hud_update_anim_time", "hud_flash_paused_anim_time = 0;", "hud_flash_paused_anim_time = 1;"],
  ["hud", "hud_update_combat_buttons", "hud_buttons[HUD_BTN_COMBAT].flags |= 1;", "hud_buttons[HUD_BTN_COMBAT].flags |= 3;"],
  ["hud", "hud_confirm_level_exit", "XSTR(\"New Area\", 656)", "XSTR(\"New Area\", 657)"],
  ["hud", "hud_level_exit_step_back_thunk", "hud_level_exit_step_back();", "hud_key_help();"],
  ["hud", "hud_level_exit_step_back", "CHAR_HM(cur_character)->set_6ac(0);", "CHAR_HM(cur_character)->set_6ac(1);"],
  ["hud", "hud_confirm_level_exit_cb", "game_frozen = true;", "game_frozen = false;"],
  ["hud", "hud_handle_keys", "party_cycle(1);", "party_cycle(2);"],
  ["hud", "hud_key_save", "save_mode[0] = true;", "save_mode[0] = false;"],
  ["hud", "hud_select_party_member", "if (c->flags & 0x8a)", "if (c->flags & 0x88)"],
  ["hud", "hud_key_playmenu", "interface_set_screen(9, 0);", "interface_set_screen(19, 0);"],
  ["hud", "hud_key_help", "interface_set_screen(22, 0);", "interface_set_screen(21, 0);"],
  ["hud", "hud_key_pause", "game_pause(0, 1);", "game_pause(1, 1);"],
  ["hud", "hud_toggle_solo_mode", "XSTR(\"Leave solo mode?\", 663)", "XSTR(\"Leave solo mode?\", 664)"],
  ["hud", "hud_key_h_cb", "if (button == 0)", "if (button != 1)"],
  ["hud", "hud_key_automap", "if (interface_get_screen() != 3)", "if (interface_get_screen() != 2)"],
  ["hud", "hud_toggle_combat_mode", "combat_mode_set(!combat_mode);", "combat_mode_set(combat_mode);"],
  ["hud", "hud_key_status", "interface_set_screen(2, 0);", "interface_set_screen(3, 0);"],
  ["hud", "hud_key_spells", "interface_set_screen(5, 0);", "interface_set_screen(4, 0);"],
  ["hud", "hud_key_journal", "interface_set_screen(10, 0);", "interface_set_screen(11, 0);"],
  ["hud", "hud_key_inventory", "identify[0] = false;", "identify[0] = true;"],
  ["hud", "hud_key_skills", "interface_set_screen(6, 0);", "interface_set_screen(7, 0);"],
  ["hud", "hud_interact_nearest", "if (d <= 3.0f && d <= best_obj_dist", "if (d <= 3.5f && d <= best_obj_dist"],
  ["hud", "quickload", "SAVEGAME_HM->set_pending_load(filename, 0);", "SAVEGAME_HM->set_pending_load(filename, 1);"],
  ["hud", "quicksave", "if (count >= 32) {", "if (count >= 31) {"],
  ["hud", "hud_key_camera", "hud_camera_forced_timer.SetTimeout(3000);", "hud_camera_forced_timer.SetTimeout(3001);"],
  ["hud", "hud_use_hot_button", "hud_target_mode = 2;", "hud_target_mode = 1;"],
  ["hud", "hud_draw_tooltips", "XSTR(\"Skills\", 677)", "XSTR(\"Skills\", 676)"],
  ["hud", "hud_update_buttons", "if (mouse_is_down(0))", "if (mouse_is_down(1))"],
  ["hud", "hud_button_action", "hud_select_party_member(2);", "hud_select_party_member(3);"],
  ["hud", "hud_portraits_handle_click", "if (mouse_is_down(1))", "if (mouse_is_down(0))"],
  ["hud", "hud_portrait_action", "hud_select_party_member(3);", "hud_select_party_member(2);"],
  ["hud", "hud_hot_buttons_handle_click", "hud_hot_button_used = hud_hot_button_hover;", "hud_hot_button_used = 0;"],
  ["hud", "hud_hot_buttons_drag", "hud_drag_flags.slot == 6 ? -1", "hud_drag_flags.slot == 5 ? -1"],
  ["hud", "hud_death_timer_frame", "gameseq_set_state(1);", "gameseq_set_state(2);"],
  ["hud", "hud_confirm_quit", "case 1:", "case 2:"],
  ["hud", "hud_confirm_quit_cb", "mp_player_disconnected(2, 0);", "mp_player_disconnected(1, 0);"],
  ["hud", "death_popup", "2, items, 11, 0, 0);", "2, items, 12, 0, 0);"],
  ["hud", "hud_draw", "255 - (int)(t * 204.0f)", "255 - (int)(t * 203.0f)"],
  ["hud", "hud_portrait_get_color", "c.r = 0x60;", "c.r = 0x61;"],
  ["hud", "hud_draw_camera_mode", "hud_camera_mode_timer.SetTimeout(4000);", "hud_camera_mode_timer.SetTimeout(4001);"],
  ["hud", "hud_draw_camera_forced_icon", "% 500;", "% 501;"],
  ["hud", "hud_draw_health_bars", "gr_set_color_ptr(&ui_color_dark_blue);", "gr_set_color_ptr(&ui_color_dark_red);"],
  ["hud", "hud_draw_animated_icons", "scale = 1.25f;", "scale = 1.3f;"],
  ["hud", "hud_draw_hot_buttons", "frame = hud_mouse_mode != 3;", "frame = hud_mouse_mode != 2;"],
  ["hud", "draw_game_over", "screen_h / 3, text", "screen_h / 4, text"],
  ["hud", "mp_draw_loading_status", "y += font_h;", "y += font_h + 1;"],
  ["hud", "hud_get_panel_height", "return hud_buttons[HUD_BTN_PORTRAIT_BKG].h;", "return hud_buttons[HUD_BTN_PORTRAIT_BKG].w;"],
  ["hud", "hud_mouse_in_panel", "if ((b->flags & 3) && point_in_rect(x, y", "if ((b->flags & 1) && point_in_rect(x, y"],
  ["hud", "hud_drag_icon_begin", "hud_drag_flags.slot = 6;", "hud_drag_flags.slot = 5;"],
  ["hud", "hud_drag_icon_end", "hud_drag_flags.active = 0;", "hud_drag_flags.active = 1;"],
  ["hud", "hud_drag_icon_draw", "gr_set_color(255, 255, 255, 128);", "gr_set_color(255, 255, 255, 127);"],
  ["hud", "hud_mode_set_5", "hud_mouse_mode = 5;", "hud_mouse_mode = 4;"],
  ["hud", "hud_party_dead", "if (screen != 0 && screen != 9)", "if (screen != 0 && screen != 8)"],
  ["hud", "hud_dead_clear_popups", "if (hud_mouse_mode == 6) {", "if (hud_mouse_mode == 5) {"],
  ["hud", "hud_mode_reset", "hud_mouse_mode = 0;", "hud_mouse_mode = 1;"],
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
const lib = join(out, "libhud.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "hud", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "hud", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_HUD"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_hud.cpp"), join(out, "rust_hud.o"));
// Every function the glue defines except the shims (hud_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("hud_cb_") && n !== "rs_hud_plant").flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "hud", "difftest.cpp"), join(out, "difftest.o"));

function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, f]) => compile(f, join(out, `unit-${k}${tag}.o`)));
  const objs = [...unitObjs, glueObj, testObj];
  const exe = join(out, `hud-difftest${tag}.exe`);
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
  const r = spawnSync(exe, [opt("--cases", "610000"), opt("--seed", "1")], { stdio: "inherit" });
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
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "61000" : "610000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("hud difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
