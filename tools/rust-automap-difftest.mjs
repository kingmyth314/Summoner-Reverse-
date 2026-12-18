// The differential test of the Rust port's automap module (2026-12-17, round 9; src/rust/notes/automap.md): the 64 ported
// functions of game/new_automap.cpp (the map screen) and game/unnamed_worldmap_automap_0x42f1e0.cpp (the world map
// markers, the map labels / corners / reveal grid, the console commands, states 7 and 9) on random states, the C++
// reference body against the Rust export, with stand-ins that log every call into other C++ and answer from a hash of the
// case and the call's place. See src/rust/pathfinding/src/automap/difftest.cpp. No game files. Made from
// tools/rust-automap-difftest.mjs (round 8).
//
//   node tools/rust-automap-difftest.mjs [--cases N (640000)] [--seed S (1)] [--no-run] [--stubs] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The unit is copied into the build folder with one deliberate one-line change in
// function NAME (the table below; never in the source tree), and the test must report differences for that function.
// --mutate all runs every mutant in turn (64,000 cases each) and prints one line per mutant; exit code 0 only if every
// mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/automap/difftest_root.rs). The units are
// compiled with RUST_AUTOMAP (their bodies become cpp_<name>), the glue modern/rust_automap.cpp for the Rust's shims; the
// glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own public names,
// which call the C++ bodies, win. Game functions and data nothing here defines are generated as stubs (a bare ret; 64 KB
// of zeroes for data: level_info, level_script_table, game_camera, savegame_state, living_list, party_list,
// localize_strings) (named by a first link; --stubs lists them). Needs CLANG_DIR (llvm-mingw) and rustc with the
// x86_64-pc-windows-gnullvm target. Output: build/automap-difftest. Exit code: the test's (0 = no difference). It links an
// exe: run it through the build lock.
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
const out = join(repo, "build", "automap-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = { am: join(src, "game", "new_automap.cpp"), wm: join(src, "game", "unnamed_worldmap_automap_0x42f1e0.cpp") };

// One deliberate change per tested function: [unit, function, text in its body, replacement]. Applied to the first
// match after the function's definition line.
const MUTANTS = [
  ["am","automap_load_bitmaps","b->h = (int)(b->h * scale + 0.5f);","b->h = (int)(b->h * scale + 0.4f);"],
  ["am","automap_init","automap_pressed_button = -1;","automap_pressed_button = -2;"],
  ["am","automap_leave","{\n}","{ automap_mouse_mode = 7; }"],
  ["am","automap_select_label","- automap_label_margin.left + 1;","- automap_label_margin.left + 2;"],
  ["am","automap_center_on_player","automap_scroll_y = automap_saved_scroll_y;","automap_scroll_y = automap_saved_scroll_x;"],
  ["am","automap_labels_update_positions","automap_label_screen_pos[i][1] = -1;","automap_label_screen_pos[i][1] = -2;"],
  ["am","automap_show_player_layer","automap_saved_scroll_y = 0;","automap_saved_scroll_y = 1;"],
  ["am","automap_set_layer","layer < level_num_layers","layer <= level_num_layers"],
  ["am","automap_update_layer_buttons","automap_buttons[4].flags |= 4;","automap_buttons[5].flags |= 4;"],
  ["am","automap_frame","automap_label_box_hover();","automap_labels_hover();"],
  ["am","automap_handle_click","interface_set_screen(6, 0);","interface_set_screen(7, 0);"],
  ["am","automap_map_point_revealed","x = automap_layer_w - 1;","x = automap_layer_w - 2;"],
  ["am","automap_update_buttons","if (mouse_is_down(0))","if (mouse_is_down(1))"],
  ["am","automap_button_action","game_play_sound(0x23, 1.0f, 0, 0, 0);","game_play_sound(0x22, 1.0f, 0, 0, 0);"],
  ["am","automap_layer_down","automap_set_layer(automap_layer - 1);","automap_set_layer(automap_layer - 2);"],
  ["am","automap_layer_up","automap_set_layer(automap_layer + 1);","automap_set_layer(automap_layer + 2);"],
  ["am","automap_drag_scroll","automap_centered = false;","automap_centered = true;"],
  ["am","automap_add_label_at_mouse","automap_label_blink_timer.SetTimeout(500);","automap_label_blink_timer.SetTimeout(501);"],
  ["am","automap_mouse_to_map_cell","*out_y >= 0 &&","*out_y > 0 &&"],
  ["am","automap_map_to_world","*out_z = my * step_z + automap_upper_left.z;","*out_z = my * step_z + automap_upper_left.x;"],
  ["am","automap_label_text_input","if ((int)strlen(label->text) < 0x1f) {","if ((int)strlen(label->text) < 0x1e) {"],
  ["am","automap_label_box_hover","automap_mouse_mode = 4;","automap_mouse_mode = 3;"],
  ["am","automap_labels_hover","automap_mouse_mode = 0;","automap_mouse_mode = 1;"],
  ["am","automap_draw","gr_set_color(255, 255, 255, 255);","gr_set_color(255, 255, 255, 254);"],
  ["am","automap_draw_map","gr_set_color(0, 128, 128, 128);","gr_set_color(0, 128, 128, 127);"],
  ["am","automap_draw_label","strcat(text, \"|\");","strcat(text, \"!\");"],
  ["am","automap_draw_title","automap_layer + 1, layers);","automap_layer + 2, layers);"],
  ["am","automap_get_panel_width","return automap_buttons[0].w;","return automap_buttons[0].h;"],
  ["am","automap_mouse_in_panel","automap_buttons[0].w,","automap_buttons[0].h,"],
  ["am","cmd_map_mask","Map_mask = false;","Map_mask = true;"],
  ["am","cmd_map_grid","Map_grid ^= 1;","Map_grid = 1;"],
  ["am","cmd_show_coordinates","Show_coordinates = true;","Show_coordinates = false;"],
  ["am","cmd_reset_map_labels","if (automap_mouse_mode != 0) {","if (automap_mouse_mode != 1) {"],
  ["wm","pxo_login_reset","pxo_login_state = 0;","pxo_login_state = 1;"],
  ["wm","worldmap_load_overlay","worldmap_overlay_h = 0;","worldmap_overlay_h = 1;"],
  ["wm","worldmap_init_locations","middle = stage >= 9 && stage < 15;","middle = stage >= 9 && stage < 14;"],
  ["wm","worldmap_frame","loc->flags |= 6;","loc->flags |= 2;"],
  ["wm","worldmap_marker_scale_for_distance","return f + 0.5f;","return f + 0.25f;"],
  ["wm","worldmap_marker_screen_angle","d.z = 0.0f;","d.z = 1.0f;"],
  ["wm","worldmap_marker_place_on_edge","* s + worldmap_center_y;","* s + worldmap_center_x;"],
  ["wm","worldmap_marker_clamp_to_edge","if (db <= 0.0f) {","if (db < 0.0f) {"],
  ["wm","worldmap_center_label","loc->label_y = v->sy - loc->label_h * 0.5f;","loc->label_y = v->sy - loc->label_h * 0.25f;"],
  ["wm","worldmap_draw_locations","if (worldmap_locations[i].flags & 6)","if (worldmap_locations[i].flags & 4)"],
  ["wm","worldmap_draw_location","loc->angle + 3.14159265f","loc->angle + 3.0f"],
  ["wm","automap_clear_all","for (y = 0; y < 64; y++)","for (y = 0; y < 63; y++)"],
  ["wm","automap_find_map_corners","lower_right.z) * 0.0625f);","lower_right.z) * 0.125f);"],
  ["wm","automap_reveal_around_party","if (layer < 0)","if (layer < 1)"],
  ["wm","automap_world_to_map","*out_y = dz /","*out_y = dx /"],
  ["wm","automap_get_world_scale","*out_z = 16.0f /","*out_z = 15.0f /"],
  ["wm","automap_world_to_reveal_cell","*out_y = (int)(dz * 0.0625f);","*out_y = (int)(dz * 0.0625f) + 1;"],
  ["wm","automap_has_map_corners","return automap_corners_found;","return !automap_corners_found;"],
  ["wm","automap_is_cell_revealed","<< 6) + x);","<< 6) + x + 1);"],
  ["wm","automap_reveal_cell","twin = 30;","twin = 31;"],
  ["wm","automap_layer_map_index","return level_layer_automap_index[layer];","return level_layer_automap_index[layer + 1];"],
  ["wm","automap_label_alloc","return automap_num_labels++;","return ++automap_num_labels;"],
  ["wm","automap_label_delete","automap_num_labels--;","automap_num_labels -= 2;"],
  ["wm","automap_labels_clear","automap_num_labels = 0;","automap_num_labels = 1;"],
  ["wm","automap_labels_reset_default","lab->type = 0;","lab->type = 1;"],
  ["wm","cmd_save_map_labels","for reading.\"","for writing.\""],
  ["wm","state_debug_help_enter","if (strlen(state7_message) == 0)","if (strlen(state7_message) <= 1)"],
  ["wm","state7_leave","state7_message[0] =","state7_message[1] ="],
  ["wm","state7_frame","gr_set_color(0x60, 0x60, 0x60, 0xff);","gr_set_color(0x61, 0x60, 0x60, 0xff);"],
  ["wm","state_credits_enter","interface_set_screen(21, NULL);","interface_set_screen(22, NULL);"],
  ["wm","state_credits_frame","cursor_visible = false;","cursor_visible = true;"],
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
const lib = join(out, "libautomap.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "automap", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "automap", "difftest_root.rs")], { encoding: "latin1", maxBuffer: 1 << 28 });
if (rr.status !== 0) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_AUTOMAP"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1", maxBuffer: 1 << 28 });
  if (r.status !== 0) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_automap.cpp"), join(out, "rust_automap.o"));
// Every function the glue defines except the shims (automap_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1", maxBuffer: 1 << 28 });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("automap_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1", maxBuffer: 1 << 28 });
if (rw.status !== 0) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "automap", "difftest.cpp"), join(out, "difftest.o"));

function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, f]) => compile(f, join(out, `unit-${k}${tag}.o`)));
  const objs = [...unitObjs, glueObj, testObj];
  const exe = join(out, `automap-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1", maxBuffer: 1 << 28 });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
    "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
  const so = join(out, `stubs${tag}.o`);
  const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${tag}.s`), "-o", so], { encoding: "latin1", maxBuffer: 1 << 28 });
  if (rs.status !== 0) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
  const l = link([so]);
  if (l.status !== 0) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return { exe, stubs };
}

const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(units, "");
  console.log(`built ${exe} (${stubs.length} stubs${args.includes("--stubs") ? `: ${stubs.join(" ")}` : ""})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "640000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[1] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[1]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const [mi, m] of list.entries()) {
  const file = join(out, `mutant-${m[0]}.cpp`);
  writeFileSync(file, mutate(readFileSync(units[m[0]], "utf8"), m));
  const { exe } = build({ ...units, [m[0]]: file }, `-mutant${mi}`);
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "64000" : "640000"), opt("--seed", "1")], { encoding: "latin1", maxBuffer: 1 << 28 });
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("automap difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
