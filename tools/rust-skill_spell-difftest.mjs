// The differential test of the Rust port's skill_spell module (2026-12-17, round 8; src/rust/notes/skill_spell.md): all
// 78 functions of game/new_skill.cpp (the Skills roll-out, screen 6) and game/new_spell.cpp (the Spells roll-out,
// screen 5) on random states, the C++ reference body against the Rust export, with stand-ins that log every call into
// other C++ and answer from a hash of the case and the call's place. See src/rust/pathfinding/src/skill_spell/difftest.cpp.
// No game files. Made from tools/rust-ui_screens-difftest.mjs (round 6).
//
//   node tools/rust-skill_spell-difftest.mjs [--cases N (780000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. The C++ unit holding NAME is copied into the build folder with one deliberate
// one-line change in function NAME (the table below; never in the source tree), and the test must report differences
// for that function. --mutate all runs every mutant in turn (39,000 cases each) and prints one line per mutant; exit
// code 0 only if every mutant was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/skill_spell/difftest_root.rs). The units are
// compiled with RUST_SKILL_SPELL (their bodies become cpp_<name>), the glue modern/rust_skill_spell.cpp for the Rust's
// shims; the glue object's functions other than the shims are renamed (llvm-objcopy --redefine-sym) so the test's own
// public names, which call the C++ bodies, win. Game functions nothing here calls are generated as stubs (named by a
// first link). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output:
// build/skill_spell-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "skill_spell-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = { skill: join(src, "game", "new_skill.cpp"), spell: join(src, "game", "new_spell.cpp") };

// One deliberate change per tested function: [unit, function, text in its body, replacement]. Applied to the first
// match after the function's definition line.
const MUTANTS = [
  ["skill", "skills_load_bitmaps", "b->h = (int)(b->h * scale + 0.5f);", "b->h = (int)(b->h * scale + 0.75f);"],
  ["skill", "skills_init", "skills_hover_row = -1;", "skills_hover_row = -2;"],
  ["skill", "skills_count_in_group", "if (cur_character->level < p->level)", "if (cur_character->level <= p->level)"],
  ["skill", "skills_update_species_tab", "case 0x90:", "case 0x91:"],
  ["skill", "skills_count_page", "case 29: SKILLS_GROUP_TAB(29, 2); break;", "case 29: SKILLS_GROUP_TAB(29, 3); break;"],
  ["skill", "skills_set_page", "skills_group_count = 0;", "skills_group_count = 1;"],
  ["skill", "skills_select_first_page", "for (i = 0; i < 6; i++) {", "for (i = 0; i < 5; i++) {"],
  ["skill", "skills_leave", "if (skills_mouse_mode >= 4 && skills_mouse_mode <= 5)", "if (skills_mouse_mode >= 5 && skills_mouse_mode <= 5)"],
  ["skill", "skills_frame", "if (skills_page == 2)", "if (skills_page == 3)"],
  ["skill", "skills_update_member_buttons", "if (count <= 1) {", "if (count < 1) {"],
  ["skill", "skills_handle_click", "skills_popup_pending = on_icon;", "skills_popup_pending = on_text;"],
  ["skill", "skills_row_hit_icon", "int w = hud_hot_button_size[resolution_index][0];", "int w = hud_hot_button_size[resolution_index][1];"],
  ["skill", "skills_row_hit_text", "w, gr_get_font_height(-1));", "w, gr_get_font_height(0));"],
  ["skill", "skills_category_tooltip", "XSTR(\"Creation skills\", 722)", "XSTR(\"Creation skills\", 723)"],
  ["skill", "skills_show_tooltip", "ui_tooltip_set(x, y, w, h, localize_string_or_invalid(s->use_description));", "ui_tooltip_set(x, y, w, h, localize_string_or_invalid(s->description));"],
  ["skill", "skills_update_buttons", "if (b->flags & 2)", "if (b->flags & 1)"],
  ["skill", "skills_button_action", "game_play_sound(0x27, 1.0f, 0, 0, 0);", "game_play_sound(0x26, 1.0f, 0, 0, 0);"],
  ["skill", "skills_goto_spells", "interface_set_screen(5, 0);", "interface_set_screen(4, 0);"],
  ["skill", "skills_page0", "skills_set_page(0);", "skills_set_page(1);"],
  ["skill", "skills_page1", "skills_set_page(1);", "skills_set_page(2);"],
  ["skill", "skills_page2", "skills_set_page(2);", "skills_set_page(3);"],
  ["skill", "skills_page3", "skills_set_page(3);", "skills_set_page(4);"],
  ["skill", "skills_page4", "skills_set_page(4);", "skills_set_page(5);"],
  ["skill", "skills_page5", "skills_set_page(5);", "skills_set_page(4);"],
  ["skill", "skills_handle_mouse", "skills_mouse_mode = 3;", "skills_mouse_mode = 4;"],
  ["skill", "skills_build_summon_menu", "skill < SKILL_BANISH_SUMMON; skill++) {", "skill < SKILL_BANISH_SUMMON - 1; skill++) {"],
  ["skill", "skills_build_aimed_attack_menu", "skills_popup_flags[skills_popup_count] = skill << 2 | 3;", "skills_popup_flags[skills_popup_count] = skill << 2 | 1;"],
  ["skill", "skills_row_hit", "return skills_row_hit_text(row) ? true : false;", "return skills_row_hit_text(row) ? false : true;"],
  ["skill", "skills_release_drag", "if (!mouse_is_down(0))", "if (!mouse_is_down(1))"],
  ["skill", "skills_summon_popup_frame", "if (skill >= 0)", "if (skill > 0)"],
  ["skill", "skills_aimed_attack_popup_frame", "character_use_skill(choice + SKILL_AIMED_ATTACK_EYES, 0, 0);", "character_use_skill(choice + SKILL_AIMED_ATTACK_ARMS, 0, 0);"],
  ["skill", "skills_draw", "ui_choice_popup_draw();", "ui_choice_popup_draw(); ui_choice_popup_draw();"],
  ["skill", "skills_draw_list", "(int)(cur_character->get_skill(skills_list[i]) * 10.0f + 0.5f)", "(int)(cur_character->get_skill(skills_list[i]) * 10.0f + 0.4f)"],
  ["skill", "skills_refresh_for_character", "skills_count_page();", "skills_update_species_tab();"],
  ["skill", "skills_get_panel_width", "return skills_buttons[0].w;", "return skills_buttons[0].h;"],
  ["skill", "skills_mouse_in_panel", "skills_buttons[0].w, skills_buttons[0].h);", "skills_buttons[0].h, skills_buttons[0].w);"],
  ["skill", "skill_is_usable", "case SKILL_SNEAK:", "case SKILL_ASSESS:"],
  ["skill", "skill_is_available", "weapon_class == 8 ? true : false;", "weapon_class == 7 ? true : false;"],
  ["skill", "character_use_skill", "user->add_ap((float)-skill_table[skill].ap_cost);", "user->add_ap((float)-skill_table[skill].ap_cost - 1.0f);"],
  ["spell", "spells_load_bitmaps", "spells_page = -1;", "spells_page = -2;"],
  ["spell", "spells_init", "spells_hover_row = -1;", "spells_hover_row = -2;"],
  ["spell", "spells_leave", "{\n}", "{ spells_page = 3; }"],
  ["spell", "spells_update_species_tab", "case 0xb9:", "case 0xba:"],
  ["spell", "spells_count_page", "case 32: SPELLS_GROUP_BUTTONS(32, 3); break;", "case 32: SPELLS_GROUP_BUTTONS(32, 4); break;"],
  ["spell", "spells_set_page", "spell_is_usable(i, 0, true)", "spell_is_usable(i, 0, false)"],
  ["spell", "spells_select_first_page", "spells_set_page(-1);", "spells_set_page(0);"],
  ["spell", "spells_frame", "spells_release_drag();", "spells_handle_mouse();"],
  ["spell", "spells_update_member_buttons", "spells_buttons[21].flags |= 4;", "spells_buttons[20].flags |= 4;"],
  ["spell", "spells_handle_click", "interface_set_screen(6, 0);", "interface_set_screen(5, 0);"],
  ["spell", "spells_row_hit_icon", "if (row < 0 || row >= spells_list_count)", "if (row < 0 || row > spells_list_count)"],
  ["spell", "spells_row_hit_text", "return point_in_rect(game_mouse_x, game_mouse_y, x, y, w, h);", "return point_in_rect(game_mouse_x, game_mouse_y, x, y, h, w);"],
  ["spell", "spells_category_tooltip", "XSTR(\"Fire spells\", 732)", "XSTR(\"Fire spells\", 733)"],
  ["spell", "spells_show_tooltip", "localize_string_or_invalid(spell_descriptions[spells_list[row]])", "localize_string_or_invalid(spell_display_names[spells_list[row]])"],
  ["spell", "spells_update_buttons", "spells_mouse_mode = 0;", "spells_mouse_mode = 1;"],
  ["spell", "spells_button_action", "ui_party_next();", "ui_party_prev();"],
  ["spell", "spells_goto_skills", "interface_set_screen(6, 0);", "interface_set_screen(5, 0);"],
  ["spell", "ui_party_prev", "party_cycle(0);", "party_cycle(1);"],
  ["spell", "ui_party_next", "party_cycle(1);", "party_cycle(0);"],
  ["spell", "spells_page0", "spells_set_page(0);", "spells_set_page(1);"],
  ["spell", "spells_page1", "spells_set_page(1);", "spells_set_page(2);"],
  ["spell", "spells_page2", "spells_set_page(2);", "spells_set_page(3);"],
  ["spell", "spells_page3", "spells_set_page(3);", "spells_set_page(4);"],
  ["spell", "spells_page4", "spells_set_page(4);", "spells_set_page(5);"],
  ["spell", "spells_page5", "spells_set_page(5);", "spells_set_page(4);"],
  ["spell", "spells_handle_mouse", "0, spells_list[spells_hover_row]);", "1, spells_list[spells_hover_row]);"],
  ["spell", "spells_row_hit", "return spells_row_hit_text(row) ? true : false;", "return spells_row_hit_text(row) ? false : true;"],
  ["spell", "spells_release_drag", "spells_mouse_mode = 0;", "spells_mouse_mode = 2;"],
  ["spell", "spells_draw", "gr_set_color(255, 255, 255, 255);", "gr_set_color(255, 255, 254, 255);"],
  ["spell", "spells_draw_list", "gr_set_color_ptr(&ui_color_highlight);", "gr_set_color_ptr(&ui_color_text);"],
  ["spell", "spells_refresh_for_character", "spells_count_page();", "spells_update_species_tab();"],
  ["spell", "spells_get_panel_width", "return spells_buttons[0].w;", "return spells_buttons[0].x;"],
  ["spell", "spells_mouse_in_panel", "spells_buttons[0].x, spells_buttons[0].y,", "spells_buttons[0].y, spells_buttons[0].x,"],
  ["spell", "character_can_cast_now", "if (c->has_status(STATUS_SILENCE))", "if (c->has_status(STATUS_BLIND))"],
  ["spell", "spell_is_usable", "if (c->spell_on_cooldown(spell))", "if (!c->spell_on_cooldown(spell))"],
  ["spell", "spells_count_in_group", "if (!cur_character || group == -1)", "if (!cur_character || group == 0)"],
  ["spell", "character_cast_spell", "hud_target_mode = 1;", "hud_target_mode = 2;"],
  ["spell", "character_use_skill_on", "target->info->level * 0.04f", "target->info->level * 0.05f"],
  ["spell", "character_cast_at_point", "hud_target_mode = -1;", "hud_target_mode = 0;"],
];

function mutate(text, [, fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const f = from.replace(/\r\n/g, "\n"), r = to.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*(\\{.*)?$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(f, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + r + t.slice(at + f.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libskill_spell.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "skill_spell", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "skill_spell", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_SKILL_SPELL"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_skill_spell.cpp"), join(out, "rust_skill_spell.o"));
// Every function the glue defines except the shims (skill_spell_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("skill_spell_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "skill_spell", "difftest.cpp"), join(out, "difftest.o"));

function build(files, tag) {
  const unitObjs = Object.entries(files).map(([k, f]) => compile(f, join(out, `unit-${k}${tag}.o`)));
  const objs = [...unitObjs, glueObj, testObj];
  const exe = join(out, `skill_spell-difftest${tag}.exe`);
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
  const r = spawnSync(exe, [opt("--cases", "780000"), opt("--seed", "1")], { stdio: "inherit" });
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
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "39000" : "390000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("skill_spell difftest total")) || "");
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
