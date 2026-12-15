// The differential test of the Rust port's spells module (2026-12-15, round 4; src/rust/notes/spells.md): all 36 ported
// functions of game/spells.cpp on random fake worlds, the C++ reference body against the Rust export, with mocks that
// log every call into other C++. See src/rust/pathfinding/src/spells/difftest.cpp. No game files.
//
//   node tools/rust-spells-difftest.mjs [--cases N (100000)] [--seed S (1)] [--no-run] [--mutate NAME|all] [--check-glue]
//
// --mutate NAME: the negative control. The C++ unit is copied into the build folder with one deliberate one-line
// change in function NAME (the table below; never in the source tree), and the test must report differences for that
// function. --mutate all runs every mutant in turn (20,000 cases each) and prints one line per mutant; exit code 0
// only if every mutant was caught.
//
// --check-glue: the glue compiled with RUST_SPELLS_CHECK keeps its public names and the test's "Rust side" calls them,
// so each case runs the real check wrapper (snapshot, Rust, restore, C++, compare) against the C++ body alone. With
// --mutate the C++ side is the mutant, and a mutant shows as the wrappers' own difference count (the trace-only
// functions are expected NOT CAUGHT there).
//
// Built as tools/rust-items-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/spells/difftest_root.rs); the unit with RUST_SPELLS (its bodies become cpp_<name>); the glue
// modern/rust_spells.cpp for the Rust's shims, its other functions renamed (llvm-objcopy --redefine-sym) so the test's
// public names, which call the C++ bodies, win; game functions nothing here calls generated as stubs (named by a
// first link). Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output:
// build/spells-difftest. Exit code: the test's (0 = no difference).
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
const out = join(repo, "build", "spells-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const unitPath = join(src, "game", "spells.cpp");

// One deliberate change per function: [function, text in its body, replacement]. Applied to the first match after
// the function's definition line.
const MUTANTS = [
  ["spells_parse_sound", "ref->handle = -1;", "ref->handle = -2;"],
  ["spells_free_strings", "spell_string_pool.Release();", "spell_string_pool.Release(); spell_string_pool.Release();"],
  ["spells_reset_runtime", "spells[i].hit_sound.handle = -1;", "spells[i].hit_sound.handle = -2;"],
  ["spell_find_by_name", "return i;", "return i + 1;"],
  ["spell_find_by_cast_id", "return i;", "return i + 1;"],
  ["spell_get_group", "return g;", "return g + 1;"],
  ["spell_get_cast_effect", "return spells[spell].cast_effect;", "return spells[spell].hit_effect;"],
  ["spell_get_effect_1c", "return spells[spell].hit_effect;", "return spells[spell].cast_effect;"],
  ["spell_get_hit_effect", "? spell_default_hit_effect : NULL", "? NULL : spell_default_hit_effect"],
  ["damage_type_to_status", "case 0x0b: return 8;", "case 0x0b: return 9;"],
  ["status_effect_modifier", "return level * 10.0f;", "return level * 11.0f;"],
  ["spell_get_duration_ms", "return 20000;", "return 20001;"],
  ["status_effect_duration", "return 5000;", "return 5001;"],
  ["spell_prepare_cast", "p.ftarget[0] = level * power * 0.05f;", "p.ftarget[0] = level * power * 0.06f;"],
  ["spell_compute_resist", "hit = 0.3f;", "hit = 0.31f;"],
  ["spell_cast_launch_effects", "fx_find_spawn_point(&spawn, t, 4.5f);", "fx_find_spawn_point(&spawn, t, 4.4f);"],
  ["spell_effect_pool_full", "return true;", "return false;"],
  ["spell_play_cast_sound", "sound_play_3d_at(h, &c->pos);", "sound_play_3d_at(h + 1, &c->pos);"],
  ["spell_play_hit_sound", "spells[spell].hit_sound.handle = -1;", "spells[spell].hit_sound.handle = -2;"],
  ["spell_play_sound_34", "spells[spell].misc_sound.handle = -1;", "spells[spell].misc_sound.handle = -2;"],
  ["spell_place_ground_effect", "aa.extent_b = 1.5f;", "aa.extent_b = 1.6f;"],
  ["spell_find_ground_points", "$ground%02d", "$ground%03d"],
  ["spell_probe_ground_point", "ray._unk18 = 0.01f;", "ray._unk18 = 0.02f;"],
  ["spell_effect_obj_set_timer", "aa.extent_a = 2.0f;", "aa.extent_a = 2.1f;"],
  ["spell_spawn_hit_fx", "aa.extent_b = 3.3f;", "aa.extent_b = 3.4f;"],
  ["spell_missile_remove", "return i;", "return i + 1;"],
  ["spell_launch_missile", "spell_missiles[i].handle = handle;", "spell_missiles[i].handle = handle + 1;"],
  ["spell_fire_missile", "spell_play_sound_34(spell, start);", "spell_play_sound_34(spell + 1, start);"],
  ["summon_create", "s->flags |= 0x103;", "s->flags |= 0x102;"],
  ["summon_dismiss", "cur_summon->ai.class_die();", ";"],
  ["spell_target_value", "return 1.0f - target->get_resistance(2);", "return 1.0f - target->get_resistance(1);"],
  ["spell_roll_amount", "party = 0.3f;", "party = 0.31f;"],
  ["spell_effect_add", "e->used = 1;", "e->used = 0;"],
  ["spell_effect_alloc", "e->slot = 0x3f;", "e->slot = 0x3e;"],
  ["spell_effect_free", "e->used = 0;", "e->used = 1;"],
  ["cmd_summon", "pos += c->orient.fvec * 4.0f;", "pos += c->orient.fvec * 5.0f;"],
];

function mutate(text, [fn, from, to]) {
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
const lib = join(out, "libspells.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "spells", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "spells", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_SPELLS"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const checkGlue = args.includes("--check-glue");
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const glueObj = compile(join(src, "modern", "rust_spells.cpp"), join(out, checkGlue ? "rust_spells-check.o" : "rust_spells.o"),
  checkGlue ? ["-DRUST_SPELLS_CHECK"] : []);
// Every function the glue defines except the shims (rs_spells_cb_*) gets another name, so the test's public names win.
const nm = spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], { encoding: "latin1" });
const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
  .filter((n) => !n.startsWith("rs_spells_cb_") && !checkGlue).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
const rw = renames.length ? spawnSync(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], { encoding: "latin1" }) : { status: 0 };
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "spells", "difftest.cpp"), join(out, checkGlue ? "difftest-check.o" : "difftest.o"),
  checkGlue ? ["-DSP_CHECK_GLUE"] : []);

function build(unitFile, tag) {
  const unitObj = compile(unitFile, join(out, `unit${tag}.o`));
  const objs = [unitObj, glueObj, testObj];
  const exe = join(out, `spells-difftest${tag}.exe`);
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
  const { exe, stubs } = build(unitPath, "");
  console.log(`built ${exe} (${stubs.length} stubs: ${stubs.join(" ")})`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, [opt("--cases", "100000"), opt("--seed", "1")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[0] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
const text = readFileSync(unitPath, "utf8");
let missed = 0;
for (const m of list) {
  const file = join(out, "mutant.cpp");
  writeFileSync(file, mutate(text, m));
  const { exe } = build(file, "-mutant");
  const r = spawnSync(exe, [opt("--cases", mut === "all" ? "20000" : "100000"), opt("--seed", "1")], { encoding: "latin1" });
  const row = new RegExp(`^\\s+${m[0]}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(r.stdout || "");
  const total = /(\d+) differences\s*$/m.exec((r.stdout || "").split("\n").find((l) => l.startsWith("spells difftest")) || "");
  const glue = /check wrappers counted (\d+) differences/.exec(r.stdout || "");
  const caught = checkGlue ? glue && Number(glue[1]) > 0 : row && Number(row[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${checkGlue ? `check wrappers counted ${glue ? glue[1] : "?"} differences` : row ? `${row[2]} differences in ${row[1]} calls of it` : "no result"}${total && !checkGlue ? `, ${total[1]} in all` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
