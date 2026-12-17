// The differential test of the Rust port's inventory module (2026-12-17, round 8; src/rust/notes/inventory.md): all 93
// functions of game/new_inventory.cpp (the inventory screen) and game/unnamed_item_info_popup_0x418580.cpp (the item
// info popup) on random states, the C++ reference body against the Rust export, with stand-ins that log every call
// into other C++ and answer from a hash of the case and the call's place. See
// src/rust/pathfinding/src/inventory/difftest.cpp. No game files. Made from tools/rust-ui_screens-difftest.mjs.
//
//   node tools/rust-inventory-difftest.mjs [--cases N (465000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit holding NAME is copied into the build folder with one deliberate
// one-line change in function NAME (the table below; never in the source tree), and the test must report differences
// for that function. --mutate all runs every mutant in turn (46,500 cases each) and prints one line per mutant; exit
// code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/inventory/difftest_root.rs). The units are
// compiled with RUST_INVENTORY (their bodies become cpp_<name>), the glue modern/rust_inventory.cpp for the Rust's
// shims; the glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own
// public names, which call the C++ bodies, win. Game functions and data nothing here defines are generated as stubs
// (functions return at once; data is 64 KB of zeros), named by a first link. Needs CLANG_DIR (llvm-mingw) and rustc
// with the x86_64-pc-windows-gnullvm target. Output: build/inventory-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "inventory-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = { inv: join(src, "game", "new_inventory.cpp"), popup: join(src, "game", "unnamed_item_info_popup_0x418580.cpp") };
const MODULE = "inventory", SHIM_PREFIX = "inventory_cb_", DEFINE = "RUST_INVENTORY";
const TEST_DIR = join(repo, "src", "rust", "pathfinding", "src", "inventory");
const DEFAULT_CASES = "465000", MUTANT_CASES = "46500";

// One deliberate change per tested function: [unit, function, text in its body, replacement]. Applied to the first
// match after the function's definition line.
const MUTANTS = [
  ["inv", "inv_cameras_parse_table", "\"inv_cameras.tbl\"", "\"inv_camera.tbl\""],
  ["inv", "inventory_load_bitmaps", "inventory_scrollbar_bm_h = (int)(inventory_scrollbar_bm_h * scale);", "inventory_scrollbar_bm_h = (int)(inventory_scrollbar_bm_h * scale + 1);"],
  ["inv", "inventory_init", "inventory_paused_game = 6;", "inventory_paused_game = 7;"],
  ["inv", "inventory_page_in_equipped", "if (i != 5 && i != 6 && c->equipment[i])", "if (i != 5 && c->equipment[i])"],
  ["inv", "inventory_update_species_tab", "inventory_buttons[4].flags &= ~1;", "inventory_buttons[4].flags &= ~2;"],
  ["inv", "inventory_update_category_buttons", "inventory_buttons[35].flags &= ~4;", "inventory_buttons[35].flags &= ~1;"],
  ["inv", "inventory_category_first_index", "for (j = 0; j < i; j++)", "for (j = 0; j <= i; j++)"],
  ["inv", "inventory_update_scrollbar", "inventory_buttons[15].flags |= 4;", "inventory_buttons[14].flags |= 4;"],
  ["inv", "inventory_update_trade_buttons", "if (count > 1 && !(game_flags & 2))", "if (count > 2 && !(game_flags & 2))"],
  ["inv", "inventory_update_equip_slots", "if (INV_EQUIP(c, 7)->type->slot == 8) {", "if (INV_EQUIP(c, 7)->type->slot == 9) {"],
  ["inv", "inventory_count_rows", "inventory_row_count = party_inventory_count;", "inventory_row_count = party_inventory_count + 1;"],
  ["inv", "inventory_leave", "if (inventory_paused_game & 4)", "if (inventory_paused_game & 8)"],
  ["inv", "inventory_mouse_in_panel", "return true;", "return x < 500;"],
  ["inv", "inventory_frame", "inventory_buttons[i].flags &= ~2;", "inventory_buttons[i].flags &= ~3;"],
  ["inv", "inventory_handle_click", "inventory_drag_start_mouse_y = game_mouse_y;", "inventory_drag_start_mouse_y = game_mouse_x;"],
  ["inv", "inventory_get_list_item", "if (row < 0 || row >= party_inventory_count)", "if (row < 0 || row > party_inventory_count)"],
  ["inv", "inventory_equip_index_for_button", "return 3;", "return 2;"],
  ["inv", "inventory_update_item_buttons", "inventory_item_actions[inventory_item_action_count] = 4;", "inventory_item_actions[inventory_item_action_count] = 3;"],
  ["inv", "inventory_can_identify", "int mask = cur_level_index == 4 ? 0x82 : 0x8a;", "int mask = cur_level_index == 4 ? 0x82 : 0x88;"],
  ["inv", "inventory_hover_tooltips", "strcpy(text, localize_strings[642]);", "strcpy(text, localize_strings[643]);"],
  ["inv", "inventory_show_item_info", "int row = inventory_scroll_pos + inventory_selected_row;", "int row = inventory_scroll_pos + inventory_selected_row + 1;"],
  ["inv", "inventory_page_up", "inventory_scroll_pos &= (inventory_scroll_pos <= 0) - 1;", "inventory_scroll_pos &= (inventory_scroll_pos < 0) - 1;"],
  ["inv", "inventory_page_down", "pos += page;", "pos += page - 1;"],
  ["inv", "inventory_button_action", "case 36:", "case 37:"],
  ["inv", "inventory_goto_other_screen", "interface_set_screen(10, 0);", "interface_set_screen(11, 0);"],
  ["inv", "inventory_goto_status", "interface_set_screen(2, 0);", "interface_set_screen(3, 0);"],
  ["inv", "inventory_prev_member", "statscreen_show_prev_member(1);", "statscreen_show_prev_member(0);"],
  ["inv", "inventory_next_member", "statscreen_show_next_member(1);", "statscreen_show_next_member(0);"],
  ["inv", "inventory_scroll_up", "inventory_scroll_pos--;", "inventory_scroll_pos -= 2;"],
  ["inv", "inventory_scroll_down", "inventory_scroll_pos++;", "inventory_scroll_pos += 2;"],
  ["inv", "inventory_goto_category0", "inventory_category_first_index(0);", "inventory_category_first_index(1);"],
  ["inv", "inventory_goto_category1", "inventory_category_first_index(1);", "inventory_category_first_index(2);"],
  ["inv", "inventory_goto_category2", "inventory_category_first_index(2);", "inventory_category_first_index(3);"],
  ["inv", "inventory_goto_category3", "inventory_category_first_index(3);", "inventory_category_first_index(4);"],
  ["inv", "inventory_goto_category4", "inventory_category_first_index(4);", "inventory_category_first_index(0);"],
  ["inv", "interface_close_screen", "interface_set_screen(0, 0);", "interface_set_screen(1, 0);"],
  ["inv", "inventory_update_buttons", "inventory_repeat_timer.SetTimeout(100);", "inventory_repeat_timer.SetTimeout(99);"],
  ["inv", "inventory_drag_scrollbar", "* inventory_row_count + 0.5f);", "* inventory_row_count + 0.25f);"],
  ["inv", "inventory_popup_result", "if (choice == -2) {", "if (choice == -3) {"],
  ["inv", "inventory_use_selected_item", "if (character_use_inventory_item(status_character, entry, status_character->handle, 0, -1))", "if (character_use_inventory_item(status_character, entry, status_character->handle, 0, -2))"],
  ["inv", "inventory_use_list_item_begin", "hud_target_mode = 1;", "hud_target_mode = 2;"],
  ["inv", "inventory_use_equipped_item_begin", "ui_using_equipped_slot = slot;", "ui_using_equipped_slot = slot + 1;"],
  ["inv", "inventory_identify_item", "if (c && !(c->flags & 0x88)) {", "if (c && !(c->flags & 0x80)) {"],
  ["inv", "inventory_confirm_destroy", "inventory_mouse_mode = 0;", "inventory_mouse_mode = 1;"],
  ["inv", "inventory_confirm_destroy_cb", "if (button == 0)", "if (button != 1)"],
  ["inv", "inventory_destroy_selected_item", "entry->count--;", "entry->count -= 2;"],
  ["inv", "inventory_drag_to_equip", "buttons[1] = 22;", "buttons[1] = 21;"],
  ["inv", "inventory_equip_item", "party_inventory_add_item(old2, 1, 1);", "party_inventory_add_item(old2, 1, 0);"],
  ["inv", "inventory_drag_from_equip", "if (inventory_pressed_button >= 21 && inventory_pressed_button <= 22) {", "if (inventory_pressed_button >= 21 && inventory_pressed_button <= 23) {"],
  ["inv", "inventory_unequip_item", "mp_send_unequip_item(status_character, slot);", "mp_send_unequip_item(status_character, slot + 1);"],
  ["inv", "inventory_swap_rings", "item_info *ring2 = character_unequip_slot(status_character, 2, 1);", "item_info *ring2 = character_unequip_slot(status_character, 2, 0);"],
  ["inv", "inventory_draw", "sprintf(gold, \"%d\", party_gold);", "sprintf(gold, \"%d\", party_gold + 1);"],
  ["inv", "inventory_draw_list_rows", "y += fh;", "y += fh + 1;"],
  ["inv", "inventory_set_row_color", "gr_set_color_ptr(&ui_color_blue);", "gr_set_color_ptr(&ui_color_red);"],
  ["inv", "inventory_draw_scrollbar", "inventory_scrollbar_y - inventory_scrollbar_bm_h + inventory_scrollbar_h,", "inventory_scrollbar_y - inventory_scrollbar_bm_h + inventory_scrollbar_h + 1,"],
  ["inv", "inventory_draw_item_model", "for (int i = 0; i < 9; i++) {", "for (int i = 0; i < 8; i++) {"],
  ["inv", "ui_render_item_mesh", "light.f14 = 0.15f;", "light.f14 = 0.25f;"],
  ["inv", "inventory_item_view_offset", "if (type->slot == 8) {", "if (type->slot == 7) {"],
  ["inv", "inventory_model_view_begin", "inventory_model_view_offset[resolution_index][slot][1];", "inventory_model_view_offset[resolution_index][slot][0];"],
  ["inv", "inventory_model_view_end", "gr_screen.offset_y = inventory_saved_view_y;", "gr_screen.offset_y = inventory_saved_view_x;"],
  ["inv", "inventory_draw_character", "int bone = status_character->info->_unk168[0];", "int bone = status_character->info->_unk168[2];"],
  ["inv", "inventory_render_character", "light.f14 = 0.1f;", "light.f14 = 0.2f;"],
  ["inv", "inventory_draw_drag_item", "if (!point_in_rect(game_mouse_x, game_mouse_y, x, y, w, h))", "if (!point_in_rect(game_mouse_x, game_mouse_y, x, y, h, w))"],
  ["inv", "inventory_draw_item_preview", "inventory_preview_view_begin(item->type->slot);", "inventory_preview_view_begin(item->type->slot + 1);"],
  ["inv", "inventory_preview_view_begin", "index = 3;", "index = 2;"],
  ["inv", "inventory_draw_equipped_hover", "if (!item || !item->type->mesh)", "if (!item)"],
  ["inv", "inventory_refresh_for_character", "inventory_update_equip_slots();", ";"],
  ["inv", "world_use_item_on_object", "hud_target_mode = -1;", "hud_target_mode = -2;"],
  ["inv", "world_use_equipped_item_on_object", "hud_target_mode = -1;", "hud_target_mode = -2;"],
  ["inv", "world_use_item_at_point", "character_use_inventory_item(cur_character, entry, -1, point, arg);", "character_use_inventory_item(cur_character, entry, -1, point, arg + 1);"],
  ["popup", "item_info_popup_load_bitmaps", "b->h = (int)(b->h * scale + 0.5f);", "b->h = (int)(b->h * scale + 0.75f);"],
  ["popup", "item_info_popup_open_item", "item_info_popup_source = POPUP_SOURCE_ITEM;", "item_info_popup_source = POPUP_SOURCE_TYPE;"],
  ["popup", "item_info_popup_setup", "item_info_popup_pressed_button = -1;", "item_info_popup_pressed_button = -2;"],
  ["popup", "item_info_popup_update_scrollbar", "item_info_popup_buttons[3].flags |= 4;", "item_info_popup_buttons[2].flags |= 4;"],
  ["popup", "item_info_popup_open_type", "if (type < 0 || type >= num_item_types)", "if (type < 0 || type > num_item_types)"],
  ["popup", "item_info_popup_frame", "item_info_popup_buttons[i].flags &= ~2;", "item_info_popup_buttons[i].flags &= ~3;"],
  ["popup", "item_info_popup_handle_click", "item_info_popup_drag_start_y = game_mouse_y;", "item_info_popup_drag_start_y = game_mouse_x;"],
  ["popup", "item_info_popup_page_up", "item_info_popup_scroll_pos &= (item_info_popup_scroll_pos <= 0) - 1;", "item_info_popup_scroll_pos &= (item_info_popup_scroll_pos < 0) - 1;"],
  ["popup", "item_info_popup_page_down", "pos += page;", "pos += page + 1;"],
  ["popup", "item_info_popup_close", "if (item_info_popup_source & POPUP_SOURCE_ITEM)", "if (item_info_popup_source & 4)"],
  ["popup", "item_info_popup_button_action", "game_play_sound(0x24, 1.0f", "game_play_sound(0x23, 1.0f"],
  ["popup", "item_info_popup_scroll_up", "item_info_popup_scroll_pos--;", "item_info_popup_scroll_pos -= 2;"],
  ["popup", "item_info_popup_scroll_down", "item_info_popup_scroll_pos++;", "item_info_popup_scroll_pos += 2;"],
  ["popup", "item_info_popup_update_buttons", "item_info_popup_repeat_timer.SetTimeout(100);", "item_info_popup_repeat_timer.SetTimeout(101);"],
  ["popup", "item_info_popup_drag_scrollbar", "* item_info_popup_line_count + 0.5f);", "* item_info_popup_line_count + 0.25f);"],
  ["popup", "item_info_popup_render", "gr_rect_mode, 1.0f);", "gr_rect_mode, 0.5f);"],
  ["popup", "item_info_popup_draw_title", "item_info_popup_title_pos[resolution_index][1],", "item_info_popup_title_pos[resolution_index][0],"],
  ["popup", "item_info_popup_draw_text", "int y = -(item_info_popup_scroll_pos * fh);", "int y = -(item_info_popup_scroll_pos * fh) + 1;"],
  ["popup", "item_info_popup_draw_scrollbar", "item_info_popup_scrollbar_y - item_info_popup_scrollbar_bm_h + item_info_popup_scrollbar_h,", "item_info_popup_scrollbar_y - item_info_popup_scrollbar_bm_h + item_info_popup_scrollbar_h + 1,"],
  ["popup", "item_info_popup_draw_model", "item_info_popup_view_end();", ";"],
  ["popup", "item_info_popup_view_begin", "item_info_popup_model_offset[resolution_index][1];", "item_info_popup_model_offset[resolution_index][0];"],
  ["popup", "item_info_popup_view_end", "gr_screen.offset_y = item_info_popup_saved_view_y;", "gr_screen.offset_y = item_info_popup_saved_view_x;"],
  ["popup", "item_info_popup_is_active", "return item_info_popup_visible;", "return !item_info_popup_visible;"],
];

function mutate(text, [, fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const f = from.replace(/\r\n/g, "\n"), r = to.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(f, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  const next = t.indexOf("\n}\n", def.index);
  if (next >= 0 && at > next) throw new Error(`mutant ${fn}: "${from}" is past the end of the function`);
  return t.slice(0, at) + r + t.slice(at + f.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libinventory.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "inventory", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(TEST_DIR, "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", DEFINE].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_inventory.cpp"), join(out, "rust_inventory.o"));
// Every function the glue defines except the shims (inventory_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith(SHIM_PREFIX)).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(TEST_DIR, "difftest.cpp"), join(out, "difftest.o"));

function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, f]) => compile(f, join(out, `unit-${k}${tag}.o`)));
  const objs = [...unitObjs, glueObj, testObj];
  const exe = join(out, `inventory-difftest${tag}.exe`);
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
  const r = spawnSync(exe, [opt("--cases", DEFAULT_CASES), opt("--seed", "1")], { stdio: "inherit" });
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
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? MUTANT_CASES : DEFAULT_CASES), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("inventory difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
