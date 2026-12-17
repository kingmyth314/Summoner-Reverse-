// The differential test of the Rust port's ui_core module (2026-12-17, round 8; src/rust/notes/ui_core.md): the 71
// ported functions of game/unnamed_interface_0x411270.cpp (the interface core) and game/unnamed_icam_0x410760.cpp (the
// UI model cameras) on random states, the C++ reference body against the Rust export, with stand-ins that log every
// call into other C++ and answer from a hash of the case and the call's place. See
// src/rust/pathfinding/src/ui_core/difftest.cpp. No game files. Made from tools/rust-ui_screens-difftest.mjs (round 6).
//
//   node tools/rust-ui_core-difftest.mjs [--cases N (710000)] [--seed S (1)] [--no-run] [--stubs] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit holding NAME is copied into the build folder with one deliberate
// one-line change in function NAME (the table below; never in the source tree), and the test must report differences
// for that function. --mutate all runs every mutant in turn (71,000 cases each, 1,000 calls per function) and prints one line per mutant; exit
// code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/ui_core/difftest_root.rs). The units are
// compiled with RUST_UI_CORE (their bodies become cpp_<name>), the glue modern/rust_ui_core.cpp for the Rust's shims;
// the glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own public
// names, which call the C++ bodies, win. Game functions nothing here calls (constructors, destructors) are generated as
// stubs (named by a first link); --stubs lists them. The exe is linked at 0x400000 and not large-address aware, as the
// game is (tools/link-build.mjs): the PTR32 fields and the choice popup's int-cast pointers need addresses below 2 GB.
// Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/ui_core-difftest.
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
const out = join(repo, "build", "ui_core-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = { interface: join(src, "game", "unnamed_interface_0x411270.cpp"), icam: join(src, "game", "unnamed_icam_0x410760.cpp") };

// One deliberate change per tested function: [unit, function, text in its body, replacement]. Applied to the first
// match after the function's definition line.
const I = "interface";
const MUTANTS = [
  ["icam", "new_icam_find", "if (table->is_item[i] == true)", "if (table->is_item[i] == false)"],
  ["icam", "new_icam_get", "(table->pbh[idx].z + 180.0f)", "(table->pbh[idx].z + 181.0f)"],
  [I, "interface_init_global", "ui_scale_640 = screen_w * 0.0015625f;", "ui_scale_640 = screen_w * 0.0015626f;"],
  [I, "interface_reset_state", "game_unpause();", ";"],
  [I, "interface_load_all", "hud_target_mode = -1;", "hud_target_mode = -2;"],
  [I, "interface_frame", "if (hud_message_timer.elapsed())", "if (!hud_message_timer.elapsed())"],
  [I, "ui_tooltip_hide_on_mouse_activity", "SetTimeout(600)", "SetTimeout(601)"],
  [I, "interface_draw", "if (interface_cur_screen != SCREEN_DIALOGUE", "if (interface_cur_screen != 12"],
  [I, "ui_tooltip_draw", "ui_tooltip_pad_top + 1, ui_tooltip_text", "ui_tooltip_pad_top + 2, ui_tooltip_text"],
  [I, "hud_draw_message", "gr_rect(0, hud_message_y", "gr_rect(1, hud_message_y"],
  [I, "hud_draw_chain_message", "x = 0;", "x = 1;"],
  [I, "interface_pulse_update", "9.424778f", "9.424779f"],
  [I, "interface_set_view_clip", "h = w / 2;", "h = w / 3;"],
  [I, "ui_load_model_lights", "\"inv-lights1.vfx\", 1", "\"inv-lights1.vfx\", 2"],
  [I, "ui_model_lights_reset", "ui_model_lights_vfx = NULL;", "ui_model_lights_vfx = (vfx_instance *)1;"],
  [I, "ui_3d_begin", "light->range * (1.0f / 256.0f)", "light->range * (1.0f / 255.0f)"],
  [I, "ui_3d_end", "light_set_all_enabled(true);", "light_set_all_enabled(false);"],
  [I, "interface_get_screen", "return interface_cur_screen;", "return interface_cur_screen + 1;"],
  [I, "interface_set_screen", "if (c->type == 7", "if (c->type == 6"],
  [I, "interface_screen_is_fullscreen", "case 19:", "case 18:"],
  [I, "interface_mouse_over_panel", "over |= tutorial_mouse_in_panel", "over &= tutorial_mouse_in_panel"],
  [I, "interface_refresh_cur_screen", "screen_refresh_table[interface_cur_screen]", "screen_refresh_table[interface_cur_screen % 6]"],
  [I, "statscreen_set_reduced_textures", "bm_set_reduced(textures[i], reduced != 0)", "bm_set_reduced(textures[i], reduced == 0)"],
  [I, "statscreen_refresh_anim", "anim = LOCO_INVENTORY;", "anim = LOCO_INVENTORY + 1;"],
  [I, "statscreen_clone_instance", "set_state_weight(status_character->loco_anims[loco_anim], 1.0f)", "set_state_weight(status_character->loco_anims[loco_anim], 0.5f)"],
  [I, "statscreen_restore_instance", "process(0.0f, false, 0)", "process(0.0f, true, 0)"],
  [I, "party_find_next_member", "if (cur_level_index != 4)", "if (cur_level_index != 5)"],
  [I, "party_find_prev_member", "if (cur_level_index != 4)", "if (cur_level_index != 3)"],
  [I, "statscreen_show_next_member", "party_find_next_member(skip_summon)", "party_find_next_member(!skip_summon)"],
  [I, "statscreen_show_prev_member", "party_find_prev_member(skip_summon)", "party_find_prev_member(!skip_summon)"],
  [I, "party_cycle", "return start != party_leader;", "return start == party_leader;"],
  [I, "point_in_rect", "px < x + w", "px <= x + w"],
  [I, "ui_get_scale", "return ui_scale;", "return ui_scale * 2.0f;"],
  [I, "ui_draw_panel_frame", "gr_set_color_ptr(&ui_color_panel_inner);", "gr_set_color_ptr(&ui_color_panel_frame);"],
  [I, "ui_draw_text_box", "gr_line(b.x, b.y, c.x, c.y", "gr_line(b.x, b.y, c.x, a.y"],
  [I, "ui_choice_popup_show", "ui_choice_popup_mouse_mode = 0;", "ui_choice_popup_mouse_mode = 1;"],
  [I, "ClearFrameFlag5bd77c", "ui_choice_popup_flags = 0;", "ui_choice_popup_flags = 1;"],
  [I, "ui_choice_popup_frame", "return -2;", "return -3;"],
  [I, "ui_choice_popup_handle_click", "game_play_sound(0x24", "game_play_sound(0x25"],
  [I, "ui_choice_popup_hit_test", "+ ui_choice_popup_title_gap[resolution_index];", ";"],
  [I, "ui_choice_popup_update_buttons", "(value >> 1) & 1", "(value >> 0) & 1"],
  [I, "ui_choice_popup_wait_release", "ui_choice_popup_mouse_mode = 0;", "ui_choice_popup_mouse_mode = 2;"],
  [I, "ui_choice_popup_draw", "gr_set_color_ptr(&ui_color_disabled);", "gr_set_color_ptr(&ui_color_highlight);"],
  [I, "ui_choice_popup_is_active", "return active != 0;", "return active == 0;"],
  [I, "ui_message_box_show", "game_play_sound(0x27", "game_play_sound(0x28"],
  [I, "ClearFrameFlag5bd504", "ui_message_box_flags = 0;", "ui_message_box_flags = 2;"],
  [I, "ui_message_box_frame", "if (ui_message_box_callback && choice >= 0)", "if (ui_message_box_callback && choice >= 1)"],
  [I, "ui_message_box_handle_click", "ui_message_box_mouse_mode = 1;", "ui_message_box_mouse_mode = 2;"],
  [I, "ui_message_box_hit_test", "+ 0.5f) + ui_message_box_x;", "+ 0.25f) + ui_message_box_x;"],
  [I, "ui_message_box_update_buttons", "ui_message_box_mouse_mode = 0;", "ui_message_box_mouse_mode = 1;"],
  [I, "ui_message_box_draw", "y += line_h;", "y += line_h + 1;"],
  [I, "ui_message_box_is_active", "return active != 0;", "return active == 0;"],
  [I, "ui_bitmap_scaled", "(int)(w * ui_scale)", "(int)(w * ui_scale + 1)"],
  [I, "ui_clear_pick_overrides", "ui_using_equipped_item = false;", "ui_using_equipped_item = true;"],
  [I, "ui_get_pick_screen_override", "*y = ui_pick_override_y;", "*y = ui_pick_override_x;"],
  [I, "ui_get_pick_world_override", "return true;", "return false;"],
  [I, "game_draw_leader_marker", "leader_marker_phase += 360.0f;", "leader_marker_phase += 359.0f;"],
  [I, "ui_input_lock", "ui_input_locked = true;", "ui_input_locked = false;"],
  [I, "ui_input_unlock", "ui_input_locked = false;", "ui_input_locked = true;"],
  [I, "options_draw_version", "gr_set_color(64, 64, 64, 255);", "gr_set_color(64, 64, 65, 255);"],
  [I, "ui_tooltip_set", "strcpy(ui_tooltip_text, text);", "strcpy(ui_tooltip_text, text + (text[0] != 0));"],
  [I, "interface_start_input_delay", "ui_tooltip_visible = false;", "ui_tooltip_visible = true;"],
  [I, "interface_input_ready", "return !ui_tooltip_visible &&", "return ui_tooltip_visible &&"],
  [I, "cutscene_draw_loading", "cutscene_loading_progress++;", "cutscene_loading_progress += 2;"],
  [I, "cutscene_begin_loading", "gr_set_color(0, 0, 0, 255);", "gr_set_color(0, 0, 1, 255);"],
  [I, "cutscene_loading_finish", "cutscene_loading_progress = cutscene_loading_total;", "cutscene_loading_progress = cutscene_loading_total - 1;"],
  [I, "hud_show_message", "SetTimeout(4000)", "SetTimeout(4001)"],
  [I, "hud_show_chain_message", "SetTimeout(4000)", "SetTimeout(3999)"],
  [I, "color_pulse_scale", "v = *g * (ui_pulse_scale_phase + bias);", "v = *g * (ui_pulse_scale_phase - bias);"],
  [I, "ui_apply_pulse_rgb", "*b = 0.0f;", "*b = 0.5f;"],
  [I, "cmd_show_ui", "ui_input_locked = !ui_input_locked;", "ui_input_locked = ui_input_locked;"],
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
const lib = join(out, "libui_core.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ui_core", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "ui_core", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_UI_CORE"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_ui_core.cpp"), join(out, "rust_ui_core.o"));
// Every function the glue defines except the shims (ui_core_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("ui_core_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "ui_core", "difftest.cpp"), join(out, "difftest.o"));

function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, f]) => compile(f, join(out, `unit-${k}${tag}.o`)));
  const objs = [...unitObjs, glueObj, testObj];
  const exe = join(out, `ui_core-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib,
    "-Wl,--image-base,0x400000", "-Wl,-Xlink=-largeaddressaware:no", "-Wl,-Xlink=-highentropyva:no", "-Wl,-Xlink=-dynamicbase:no"],
    { encoding: "latin1" });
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
  const r = spawnSync(exe, [opt("--cases", "710000"), opt("--seed", "1")], { stdio: "inherit" });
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
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "71000" : "710000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("ui_core difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
