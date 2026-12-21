// The differential test of the Rust port's tables_game module (2026-12-20, round 12; src/rust/notes/tables_game.md): the
// ten table parsers, the C++ reference (cpp_<name>) against the public names of modern/rust_tables_game.cpp (the glue's
// frame, then the Rust), on every real table they read (taken read-only from the test folder's tables.vpp, written to
// build/tables_game-difftest/tables.bin, never into the repository), on made-up broken tables and on a generated
// conversation. See src/rust/pathfinding/src/tables_game/difftest.cpp.
//
//   node tools/rust-tables_game-difftest.mjs [--cases N (20000)] [--seed S (1)] [--game DIR] [--no-run] [--mutate NAME|all]
//
// --game DIR: the folder with tables.vpp (default SUMMONER_GAME, else the toolchain's rebuilt-test folder). Without one,
// only the generated conversation runs.
// --mutate NAME: the negative control: the unit is copied into the build folder with one deliberate change in function
// NAME (the table below; never in the source tree), and the test must report differences for that function. --mutate all
// runs every mutant in turn (that function's cases only) and prints one line each; exit code 0 only if each was caught.
//
// Built as tools/rust-characterinfo-difftest.mjs builds its test: the Rust module alone with rustc
// (src/rust/pathfinding/src/tables_game/difftest_root.rs); the eight units with RUST_TABLES_GAME (the ported bodies become
// cpp_<name>); the real TextFile, StringPool, NoRlsAllocPool, plain strings, the conversation records and the character
// tables and the checksum (vsdk/parse.cpp, stringpool.cpp, norlsallocpool.cpp, plainstring.cpp, game/conversation.cpp,
// characterinfo.cpp, vsdk/unnamed_crc32_0x5520d0.cpp);
// the glue modern/rust_tables_game.cpp unchanged (its public names are the Rust side); every game function and datum
// nothing here defines generated as a stub (a function logs "STUB <name>" and returns 0, a datum is 64 KB of zeros).
// Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/tables_game-difftest.
// The report is on stderr; exit code: the test's (0 = no difference, every real table parsed).
import { mkdirSync, existsSync, writeFileSync, readFileSync, openSync, readSync, closeSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";
import { readDirectory } from "./vpp.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "tables_game-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const UNITS = {
  boss: join(src, "game", "boss_ai.cpp"), gs: join(src, "game", "gamesound.cpp"), items: join(src, "game", "items.cpp"),
  credits: join(src, "game", "new_credits.cpp"), spells: join(src, "game", "spells.cpp"),
  dlg: join(src, "game", "unnamed_dialogue_table_0x4feb50.cpp"), xp: join(src, "game", "unnamed_experience_0x489930.cpp"),
  snd: join(src, "vsdk", "unnamed_snd_0x5204c0.cpp"),
};
const SUPPORT = ["vsdk/parse.cpp", "vsdk/stringpool.cpp", "vsdk/norlsallocpool.cpp", "vsdk/plainstring.cpp", "game/conversation.cpp",
  "game/characterinfo.cpp", "vsdk/unnamed_crc32_0x5520d0.cpp"].map((p) => join(src, ...p.split("/")));

// One deliberate change per function: [unit, function, text in its body, replacement]. Applied to the first match after
// the function's definition line. Two in each of the two large functions: one early, one late.
const MUTANTS = [
  ["boss", "boss_ai_parse_table", "a->flags |= BOSS_ATTACK_PUSH;", "a->flags |= BOSS_ATTACK_TRIP;"],
  ["gs", "music_feedback_parse_tables", "party = 2;", "party = 1;"],
  ["gs", "surfaces_parse_table", "surface_default = 2;", "surface_default = 3;"],
  ["items", "items_parse_table", "t->slot = 4;", "t->slot = 3;"],
  ["items", "items_parse_table", "t->armour_textures[1][hero][1] = t->armour_textures[0][hero][1];", ";"],
  ["items", "materials_parse_table", "materials[i].speed_mult = tf.ParseFloat();", "materials[i].speed_mult = tf.ParseFloat() + 1.0f;"],
  ["credits", "credits_parse_table", "credits_line_count++;\n                start = end;", "credits_line_count += 2;\n                start = end;"],
  ["spells", "spells_parse_table", "spells[i].flags |= SPELL_FADE_PROPS;", "spells[i].flags |= SPELL_STATUS_CHANGE;"],
  ["dlg", "parse_table", "speaker->move_out_time = (ushort)tf.ParseInt();", "speaker->move_out_time = (ushort)tf.ParseInt() + 1;"],
  ["dlg", "parse_table", "topic->push_clear_important(r);", "topic->push_set_important(r);"],
  ["xp", "experience_parse_table", "i = NUM_XP_LEVELS, lv", "i = NUM_XP_LEVELS - 1, lv"],   // (ParseInt -> ParseFloat on the level number was not caught: both consume the token alike)
  ["snd", "sounds_parse_table", "sounds_parse_entry(&tf, i);", "sounds_parse_entry(&tf, i + 1);"],
];
const FN_ROW = { parse_table: "conversation::parse_table" };

function mutate(text, [, fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w \\*:]*\\b${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

// The real tables (read-only from the game folder's tables.vpp).
const game = opt("--game", process.env.SUMMONER_GAME || join(process.env.USERPROFILE || "", "SummonerToolchain", "rebuilt-test"));
const tablesBin = join(out, "tables.bin");
const want = /^(items|materials|spells|experience|sounds|music|feedback|credits)\.tbl$|_boss\.tbl$|_surfaces\.tbl$|_dlg\.tbl$/i;
let haveTables = false;
const vpp = join(game, "tables.vpp");
if (existsSync(vpp)) {
  const dir = readDirectory(vpp);
  const files = dir.files.filter((f) => want.test(f.name));
  const fd = openSync(vpp, "r");
  const parts = [Buffer.alloc(4)];
  parts[0].writeUInt32LE(files.length, 0);
  for (const f of files) {
    const b = Buffer.alloc(f.size);
    readSync(fd, b, 0, f.size, f.offset);
    const hdr = Buffer.alloc(4);
    hdr.writeUInt32LE(f.size, 0);
    parts.push(Buffer.from(f.name + "\0", "latin1"), hdr, b);
  }
  closeSync(fd);
  writeFileSync(tablesBin, Buffer.concat(parts));
  haveTables = true;
  console.log(`${files.length} real tables from ${vpp}`);
} else {
  console.log(`no ${vpp}: the generated conversation only`);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const lib = join(out, "libtables_game.a");
const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "tables_game", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib,
  join(repo, "src", "rust", "pathfinding", "src", "tables_game", "difftest_root.rs")], { encoding: "latin1" });
if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_TABLES_GAME"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const supportObjs = SUPPORT.map((u, i) => compile(u, join(out, `support${i}.o`)));
// The glue as the game builds it (the frames in Rust: RUST_FILE_OBJECTS and RUST_ALLOCATORS; the difftest defines their C names).
const glueObj = compile(join(src, "modern", "rust_tables_game.cpp"), join(out, "rust_tables_game.o"), ["-DRUST_FILE_OBJECTS", "-DRUST_ALLOCATORS"]);
const testObj = compile(join(repo, "src", "rust", "pathfinding", "src", "tables_game", "difftest.cpp"), join(out, "difftest.o"));
const unitObj = {};
for (const [k, u] of Object.entries(UNITS)) unitObj[k] = compile(u, join(out, `${k}.o`));

function build(mutantKey, mutantFile, tag) {
  const objs = [...Object.entries(unitObj).map(([k, o]) => (k === mutantKey ? compile(mutantFile, join(out, `${k}${tag}.o`)) : o)),
    ...supportObjs, glueObj, testObj];
  const exe = join(out, `tables_game-difftest${tag}.exe`);
  const link = (extra) => spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib], { encoding: "latin1" });
  const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
  const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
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

const runArgs = (cases) => [String(cases), opt("--seed", "1"), ...(haveTables ? [tablesBin] : [])];
const mut = opt("--mutate");
if (!mut) {
  const { exe, stubs } = build(null, null, "");
  console.log(`built ${exe} (${stubs.length} stubs)`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe, runArgs(opt("--cases", "20000")), { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[1] === mut || FN_ROW[m[1]] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[1]).join(", ")}`); process.exit(2); }
let missed = 0;
for (const m of list) {
  const file = join(out, `mutant-${m[0]}.cpp`);
  writeFileSync(file, mutate(readFileSync(UNITS[m[0]], "utf8"), m));
  const { exe } = build(m[0], file, "-mutant");
  const row = FN_ROW[m[1]] || m[1];
  const r = spawnSync(exe, runArgs(opt("--cases", "3000")), { encoding: "latin1", env: { ...process.env, TG_DIFFTEST_ONLY: row } });
  const text = r.stderr || "";
  const rowm = new RegExp(`^\\s+${row.replace(/:/g, "\\:")}\\s+(\\d+) calls\\s+(\\d+) differences`, "m").exec(text);
  const caught = rowm && Number(rowm[2]) > 0;
  if (!caught) missed++;
  console.log(`mutant ${row} (${m[2].split("\n")[0].slice(0, 50)}): ${rowm ? `${rowm[2]} differences in ${rowm[1]} calls` : `no result (exit ${r.status})`} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
process.exit(missed ? 1 : 0);
