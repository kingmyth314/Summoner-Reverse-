// The differential test of the Rust port's shops module (2026-12-17, round 8; src/rust/notes/shops.md): all 50
// functions of game/new_buysell.cpp (the shop, screen 7) and game/item_paging.cpp (item mesh paging) on random states,
// the C++ reference body against the Rust export, with stand-ins that log every call into other C++ and answer from a
// hash of the case and the call's place. See src/rust/pathfinding/src/shops/difftest.cpp. No game files. Made from
// tools/rust-shops-difftest.mjs (round 6).
//
//   node tools/rust-shops-difftest.mjs [--cases N (500000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit holding NAME is copied into the build folder with one deliberate
// one-line change in function NAME (the table below; never in the source tree), and the test must report differences
// for that function. --mutate all runs every mutant in turn (50,000 cases each) and prints one line per mutant; exit
// code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/shops/difftest_root.rs). The units are
// compiled with RUST_SHOPS (their bodies become cpp_<name>), the glue modern/rust_shops.cpp for the Rust's shims; the
// glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own public
// names, which call the C++ bodies, win. Game functions and data nothing here defines are generated as stubs (named by
// a first link; data as zeroed 64 KB blocks: living_list, party_list, gr_screen). Needs CLANG_DIR (llvm-mingw) and
// rustc with the x86_64-pc-windows-gnullvm target. Output: build/shops-difftest. Exit code: the test's (0 = no
// difference).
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
const out = join(repo, "build", "shops-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = { bs: join(src, "game", "new_buysell.cpp"), ip: join(src, "game", "item_paging.cpp") };

// One deliberate change per tested function: [unit, function, text in its body, replacement]. Applied to the first
// match after the function's definition line.
const MUTANTS = [
  ["bs","buysell_update_button_states","buysell_buttons[36].flags &= ~4;","buysell_buttons[35].flags &= ~4;"],
  ["bs","buysell_get_list_item","return &buysell_list_entries[row];","return &buysell_list_entries[row + 1];"],
  ["bs","shop_find_item_type","return -1;","return -2;"],
  ["bs","bs_cameras_parse_table","\"bs_cameras.tbl\"","\"bs_camera.tbl\""],
  ["bs","buysell_load_bitmaps","buysell_scrollbar_bm_w = (int)(buysell_scrollbar_bm_w * scale);","buysell_scrollbar_bm_w = (int)(buysell_scrollbar_bm_w * scale + 0.5f);"],
  ["bs","buysell_init","buysell_paused_game = 6;","buysell_paused_game = 7;"],
  ["bs","buysell_set_category","buysell_buttons[32].flags |= 1;","buysell_buttons[31].flags |= 1;"],
  ["bs","buysell_update_category_buttons","if (buysell_category_first_index(2) >= 0) {","if (buysell_category_first_index(3) >= 0) {"],
  ["bs","buysell_category_first_index","if (item_type_shop_category(entry->item_type) == category)","if (item_type_shop_category(entry->item_type) != category)"],
  ["bs","buysell_update_scrollbar","+ 0.5f)","+ 0.25f)"],
  ["bs","buysell_count_party_items","buysell_row_count++;","buysell_row_count += 2;"],
  ["bs","buysell_leave","buysell_shop = 0;","buysell_shop = buysell_shop;"],
  ["bs","buysell_frame","case 2:","case 3:"],
  ["bs","buysell_handle_click","buysell_repeat_timer.SetTimeout(500);","buysell_repeat_timer.SetTimeout(400);"],
  ["bs","buysell_category_tooltip","localize_strings[642]","localize_strings[643]"],
  ["bs","buysell_page_up","if (buysell_scroll_pos >= 0)","if (buysell_scroll_pos > 0)"],
  ["bs","buysell_page_down","pos += page;","pos += page - 1;"],
  ["bs","buysell_buy_item","party_inventory_add_type(entry->item_type, 1, -1, 1);","party_inventory_add_type(entry->item_type, 1, 0, 1);"],
  ["bs","buysell_sell_item","party_gold += entry->price;","party_gold += entry->price + 1;"],
  ["bs","buysell_button_action","game_play_sound(0x28, 1.0f","game_play_sound(0x29, 1.0f"],
  ["bs","buysell_goto_status","interface_set_screen(2, 0);","interface_set_screen(3, 0);"],
  ["bs","buysell_goto_inventory","interface_set_screen(10, 0);","interface_set_screen(11, 0);"],
  ["bs","buysell_scroll_up","buysell_scroll_pos--;","buysell_scroll_pos -= 2;"],
  ["bs","buysell_scroll_down","buysell_scroll_pos++;","buysell_scroll_pos += 2;"],
  ["bs","buysell_goto_weapons","buysell_category_first_index(0);","buysell_category_first_index(1);"],
  ["bs","buysell_goto_armor","buysell_category_first_index(1);","buysell_category_first_index(2);"],
  ["bs","buysell_goto_magic_items","buysell_category_first_index(2);","buysell_category_first_index(3);"],
  ["bs","buysell_goto_jewelry","buysell_category_first_index(3);","buysell_category_first_index(4);"],
  ["bs","buysell_goto_misc","buysell_category_first_index(4);","buysell_category_first_index(0);"],
  ["bs","buysell_show_item_info","if (buysell_selected_item >= 0) {","if (buysell_selected_item > 0) {"],
  ["bs","buysell_update_buttons","buysell_repeat_timer.SetTimeout(100);","buysell_repeat_timer.SetTimeout(50);"],
  ["bs","buysell_drag_scrollbar","* buysell_row_count + 0.5f);","* buysell_row_count + 0.25f);"],
  ["bs","buysell_draw","sprintf(gold, \"%d\", party_gold);","sprintf(gold, \"%d\", party_gold + 1);"],
  ["bs","buysell_draw_item_list","gr_set_color_ptr(&ui_color_blue);","gr_set_color_ptr(&ui_color_red);"],
  ["bs","buysell_draw_scrollbar","int n = buysell_scrollbar_h / buysell_scrollbar_bm_h;","int n = buysell_scrollbar_h / buysell_scrollbar_bm_h + 1;"],
  ["bs","buysell_draw_item_model","ui_3d_begin(&pos);","ui_3d_begin((vector3 *)&orient);"],
  ["bs","buysell_model_view_begin","+ buysell_model_view_offset[resolution_index][1];","+ buysell_model_view_offset[resolution_index][0];"],
  ["bs","buysell_model_view_end","gr_screen.offset_y = buysell_saved_view_y;","gr_screen.offset_y = buysell_saved_view_x;"],
  ["bs","buysell_render_item_mesh","light.f14 = 0.15f;","light.f14 = 0.25f;"],
  ["bs","shop_set_shopkeeper_from_char","((Character *)character)->name)","((Character *)character)->name + 1)"],
  ["bs","ui_has_owner_character","return buysell_shop != 0;","return buysell_shop == 0;"],
  ["bs","ui_return_true","return true;","return x < 500;"],
  ["ip","item_page_in_stub","return 0;","return type->kind == 1;"],
  ["ip","item_page_in_mesh","\"$drop-ground02\"","\"$drop-ground03\""],
  ["ip","item_type_page_in","set_current_mempool(item_page_slots[ITEM_PAGE_SLOT_TYPE].pool);","set_current_mempool(item_page_slots[ITEM_PAGE_SLOT_POPUP].pool);"],
  ["ip","items_reset_paging","item_page_slots[i].vim_arg = -1;","item_page_slots[i].vim_arg = 0;"],
  ["ip","item_page_in","item_page_slots[slot].vim_arg = -1;","item_page_slots[slot].vim_arg = 0;"],
  ["ip","item_page_out_all","item_page_slots[other].paged = 1;","item_page_slots[other].paged = 2;"],
  ["ip","item_type_is_paged_in","if (type < 0)","if (type < 1)"],
  ["ip","item_paging_find_player_slot","*slot1 = 6;","*slot1 = 5;"],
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
const lib = join(out, "libshops.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "shops", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "shops", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_SHOPS"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_shops.cpp"), join(out, "rust_shops.o"));
// Every function the glue defines except the shims (shops_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("shops_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "shops", "difftest.cpp"), join(out, "difftest.o"));

function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, f]) => compile(f, join(out, `unit-${k}${tag}.o`)));
  const objs = [...unitObjs, glueObj, testObj];
  const exe = join(out, `shops-difftest${tag}.exe`);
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
  const r = spawnSync(exe, [opt("--cases", "500000"), opt("--seed", "1")], { stdio: "inherit" });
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
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "50000" : "500000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("shops difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
