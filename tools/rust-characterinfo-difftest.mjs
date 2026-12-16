// The differential test of the Rust port's characterinfo module (2026-12-15, round 5; src/rust/notes/characterinfo.md):
// all 65 ported functions of game/characterinfo.cpp on random fake worlds and generated .tbl text, the C++ reference body
// against the Rust export, with mocks that log every call into other C++ (name and arguments, in order). See
// src/rust/pathfinding/src/characterinfo/difftest.cpp. No game files.
//
//   node tools/rust-characterinfo-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME: the negative control. game/characterinfo.cpp is copied into the build folder with one deliberate
// one-line change in function NAME (the table below; never in the source tree), and the test must report differences
// for that function. --mutate all runs every mutant in turn (the mutated function's cases only: about 600 of 40,000) and prints
// one line per mutant; exit code 0 only if every mutant was caught.
//
// Built as tools/rust-gameplay-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/characterinfo/difftest_root.rs, which owns the tables as in the game); the unit with
// RUST_CHARACTERINFO (the ported bodies become cpp_<name>, the tables are not defined) and vsdk/parse.cpp unchanged (the
// real TextFile); the glue modern/rust_characterinfo.cpp for the Rust's shims, its other functions renamed
// (llvm-objcopy --redefine-sym) so the test's public names win; every game function and datum nothing here defines
// generated as a stub (a function logs "STUB <name>" and returns 0, a datum is 64 KB of zeros). Needs CLANG_DIR
// (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/characterinfo-difftest. The report is
// on stderr; exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "characterinfo-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNITS = { ci: join(src, "game", "characterinfo.cpp"), pf: join(src, "vsdk", "parse.cpp") };

// One deliberate change per function: [unit, function, text in its body, replacement]. Applied to the first match
// after the function's definition line.
const MUTANTS = [
  ["ci", "move_skip_on_level", "if (m->category == 5)", "if (m->category == 6)"],
  ["ci", "characterinfo_load_party", "charinfo_cast_spells_used++;", "charinfo_cast_spells_used += 2;"],
  ["ci", "characterinfo_parse_table", "info->intelligence = 0.5f;", "info->intelligence = 0.25f;"],
  ["ci", "characterinfo_add_move", "move_info_free_list = m->next;", "move_info_free_list = m;"],
  ["ci", "move_info_free", "move_info_free_list = m;", "move_info_free_list = m->next;"],
  ["ci", "sound_ref_parse", "(tf->ParseFloat() * 255.0f)", "(tf->ParseFloat() * 254.0f)"],
  ["ci", "characterinfo_parse_name", "info->species = species_table[i].species;", "info->species = species_table[i].species + 1;"],
  ["ci", "characterinfo_parse_resistances", "info->resistance.level[i] = 2;", "info->resistance.level[i] = 3;"],
  ["ci", "living_entity_setup_head", "info->head_height = out_pos.len() + 0.1f;", "info->head_height = out_pos.len() + 0.2f;"],
  ["ci", "charinfo_find_by_name", "return i;", "return i + 1;"],
  ["ci", "charinfo_find_by_species", "return i;", "return i + 1;"],
  ["ci", "summon_find_charinfo", "(skill_table[i].flags & 4)", "(skill_table[i].flags & 8)"],
  ["ci", "summon_skill_creature_name", "return \"\";", "return \"x\";"],
  ["ci", "charinfo_find_move_any", "m->variant == 1)", "m->variant == 2)"],
  ["ci", "charinfo_find_move", "if (!loaded_only)", "if (loaded_only)"],
  ["ci", "charinfo_find_move_alt", "if (!loaded_only)", "if (loaded_only)"],
  ["ci", "charinfo_collect_moves", "m->id <= 5", "m->id <= 4"],
  ["ci", "multi_charinfo_slot", "for (i = 0; i < 4; i++)", "for (i = 0; i < 3; i++)"],
  ["ci", "move_get_trigger_time", "return 0.0f;", "return 1.0f;"],
  ["ci", "skill_is_summon", ">> 2) & 1", ">> 1) & 1"],
  ["ci", "character_can_use_summon", "if (All_summons)\n        return true;", "if (All_summons)\n        return false;"],
  ["ci", "skill_has_flag8", ">> 3) & 1", ">> 4) & 1"],
  ["ci", "skill_is_combat_special", "skill <= SKILL_AIMED_ATTACK", "skill < SKILL_AIMED_ATTACK"],
  ["ci", "charinfo_load_move_anim", "m->triggers[i].time * 30.000002f", "m->triggers[i].time * 30.0f"],
  ["ci", "charinfo_remap_town_moves", "REMAP_LIST(13);", ";"],
  ["ci", "str_hash_nocase_rol6", "_rotl(h, 6)", "_rotl(h, 5)"],
  ["ci", "charinfo_mark_anims_loaded", "info->anim_class = 0xffffffff;", "info->anim_class = 0xfffffffe;"],
  ["ci", "character_reinit_anims", "case 3: c->default_prop_tag = 3;", "case 3: c->default_prop_tag = 4;"],
  ["ci", "charinfo_free_moves", "ca->unlock_skeleton_count();", ";"],
  ["ci", "charinfo_mark_anims_unloaded", "info->anim_class = 0;", "info->anim_class = 1;"],
  ["ci", "charinfo_unload_anims", "m->sound.handle = -1;", "m->sound.handle = -2;"],
  ["ci", "charinfo_page_in_sounds", "snd_load(info->footstep_sounds_b[set][i], 0);", "snd_load(info->footstep_sounds_b[set][i], 1);"],
  ["ci", "offense_point_name", "return offense_point_names[i];", "return offense_point_names[i ^ 1];"],
  ["ci", "characterinfo_level_unload", "char_infos[i].anim_class = 0;", "char_infos[i].anim_class = 1;"],
  ["ci", "resistance_level_damage_mult", "case 1: mult = 1.5f; break;", "case 1: mult = 1.25f; break;"],
  ["ci", "summon_skill_from_creature_name", "return i;", "return i + 1;"],
  ["ci", "skill_find_by_display_name", "return i;", "return i + 1;"],
  ["ci", "charinfo_find_anim", "return m->anim;", "return m->anim + 1;"],
  ["ci", "charinfo_select_mempool", "summon_mempool.offset = 0;", "summon_mempool.offset = 1;"],
  ["ci", "chain_config_set", "\"chainconfig%d%d\"", "\"chainconfig%d%d \""],
  ["ci", "chain_config_get", "if (!skill) {", "if (skill < 0) {"],
  ["ci", "chain_points_set", "\"chainpts%d%d\"", "\"chainpts%d%d.\""],
  ["ci", "chain_points_get", "\"chainpts%d%d\"", "\"chainpts%d%d.\""],
  ["ci", "chain_config_reset_defaults", "chain_points_set(species, 3, 0);", "chain_points_set(species, 3, 1);"],
  ["ci", "character_set_chain_skill", "if (species >= 4)", "if (species >= 3)"],
  ["ci", "character_get_chain_skill", "if (c && c->ap >= 1)", "if (c && c->ap >= 2)"],
  ["ci", "character_cycle_default_chain", "p->default_chain = 3;", "p->default_chain = 4;"],
  ["ci", "character_learn_chain_skill", "cost * 0.23f", "cost * 0.24f"],
  ["ci", "chain_count_unlocked_skills", "n++;", "n += 2;"],
  ["ci", "chain_get_unlocked_skill", "if (k == n)", "if (k == n + 1)"],
  ["ci", "chain_config_find_skill", "return i;", "return i + 1;"],
  ["ci", "chain_skill_get_points", "return 0;", "return 1;"],
  ["ci", "chain_skill_set_points", "chain_skill_table[i].slot, points);", "chain_skill_table[i].slot, points + 1);"],
  ["ci", "species_is_hero", "return species <= SPECIES_ROSALIND;", "return species < SPECIES_ROSALIND;"],
  ["ci", "characterinfo_find_multi_slot", "multi_charinfo_slots[i].used = 1;", "multi_charinfo_slots[i].used = 2;"],
  ["ci", "multi_charinfo_slot_release", "if (game_flags & 1)", "if (game_flags & 4)"],
  ["ci", "multi_charinfo_slots_clear", "multi_charinfo_slots[i].used = 0;", "multi_charinfo_slots[i].used = 1;"],
  ["ci", "charinfo_get_multi_appearance", "return slot->textures;", "return slot->textures + 1;"],
  ["ci", "cmd_All_summons", "All_summons ^= 1;", "All_summons = 1;"],
  ["ci", "cmd_Quick_combo", "Quick_combo ^= 1;", "Quick_combo = 1;"],
  ["ci", "characterinfo_load_party_anims", "pool = &jekhar_anim_mempool;", "pool = &flece_anim_mempool;"],
  ["ci", "level_load_preload", "strcat(name, \".svf\");", "strcat(name, \".svg\");"],
  ["ci", "characterinfo_alloc_level_buffers", "flece_anim_buffer_size = 0x57800;", "flece_anim_buffer_size = 0x57000;"],
  ["ci", "statscreen_load_anim", "statscreen_mempool.Copy((char *)statscreen_anim_buffer, 0x7800, \"statscreen\");", "statscreen_mempool.Copy((char *)statscreen_anim_buffer, 0x7000, \"statscreen\");"],
  ["ci", "statscreen_unload_anim", "c->anim_statscreen = -1;", "c->anim_statscreen = -2;"],
  // three more in the parser: late in a record (the triggers, the hurt-variation unlink, the alternates)
  ["ci", "characterinfo_parse_table", "tf.ParseFloat() * 0.03333333f", "tf.ParseFloat() * 0.0333333f"],
  ["ci", "characterinfo_parse_table", "move_info_free(m);", ";"],
  ["ci", "characterinfo_parse_table", "alt->alt_index = 1;", "alt->alt_index = 2;"],
];

function mutate(text, [, fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libcharacterinfo.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "characterinfo", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "characterinfo", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_CHARACTERINFO"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_characterinfo.cpp"), join(out, "rust_characterinfo.o"));
// Every function the glue defines except the shims (rs_characterinfo_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_characterinfo_cb_")).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "characterinfo", "difftest.cpp"), join(out, "difftest.o"));

function build(unitFiles, tag) {
  const objs = [compile(unitFiles.ci, join(out, `ci${tag}.o`)), (unitFiles.pf === UNITS.pf && existsSync(join(out, "pf.o")) ? join(out, "pf.o") : compile(unitFiles.pf, join(out, `pf${tag}.o`))), glueObj, testObj];
  const exe = join(out, `characterinfo-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
  // A function stub (a mangled name, or a name the C++ calls) logs itself; a datum is zeros.
  const isFn = (s) => s.startsWith("_Z") && !s.startsWith("_ZTV") && !s.startsWith("_ZTI") && !s.startsWith("_ZTS");
  const fns = stubs.filter(isFn), data = stubs.filter((s) => !isFn(s));
  writeFileSync(join(out, `stubs${tag}.s`), "\t.text\n" + fns.map((s, i) =>
    `\t.globl\t${s}\n${s}:\n\tleaq\t.Lname${i}(%rip), %rcx\n\tjmp\tdifftest_stub_hit\n`).join("") +
    "\t.section\t.rdata,\"dr\"\n" + fns.map((s, i) => `.Lname${i}:\n\t.asciz\t"${s}"\n`).join("") +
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
  const { exe, stubs } = build(UNITS, "");
  console.log(`built ${exe} (${stubs.length} stubs: ${stubs.join(" ")})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[1] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[1]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, `mutant-${m[0]}.cpp`);
  writeFileSync(file, mutate(readFileSync(UNITS[m[0]], "utf8"), m));
  const { exe } = build({ ...UNITS, [m[0]]: file }, "-mutant");
    // only the mutated function's cases (its own row decides; parse.cpp is unchanged, so its object is reused)
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "40000" : "100000"), opt("--seed", "1")],
    { encoding: "latin1", env: { ...process.env, CI_DIFFTEST_ONLY: m[1] } });
  const text = r.stderr || "";
  const row = new RegExp(`^\\s+${m[1]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(text);
  const total = /characterinfo difftest: (\d+) differences/.exec(text);
  const caught = row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[1]}: ${row ? `${row[2]} differences in ${row[1]} calls of it` : `no result (exit ${r.status})`}${total ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
