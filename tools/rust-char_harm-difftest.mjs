// The differential test of the Rust port's module char_harm (2026-12-19, round 11; src/rust/notes/char_harm.md): the real
// unit game/living_entity.cpp and the real glue modern/rust_char_harm.cpp in check mode (the C++ is recorded, the Rust
// replayed against the record) over random fake worlds. See src/rust/pathfinding/src/char_harm/difftest.cpp. No game files.
//
//   node tools/rust-char_harm-difftest.mjs [--cases N (200000)] [--seed S (1)] [--only FUNCTION] [--no-run]
//        [--mutate NAME[,NAME...]|all] [--jobs N (3)]
//
// --mutate NAME: the negative control. The module's Rust files are copied into the build folder with one deliberate
// one-line change in function NAME (the table below; never in the source tree) and the test must report a difference in
// that function (or crash or hang after one: a wrong call order can end the run). --mutate all runs every mutant, N at a time,
// 60,000 cases each, and prints one line per mutant; exit code 0 only if every mutant was caught.
//
// The unit's definitions that the test replaces with mocks (play_move, set_floating_text and the others of the two
// other character modules) are renamed in its object (llvm-objcopy --redefine-sym), so the test's own win; game
// functions nothing here calls are generated as stubs (named by a first link). Needs CLANG_DIR (llvm-mingw) and rustc
// with the x86_64-pc-windows-gnullvm target. Output: build/char_harm-difftest. Exit code: the test's (0 = no difference).
import { mkdirSync, existsSync, writeFileSync, readFileSync, readdirSync } from "node:fs";
import { spawn, spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "char_harm-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const rsSrc = join(repo, "src", "rust", "pathfinding", "src");
const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");

// One deliberate change per function: [function, file, text after `fn <function's Rust name>(`, replacement, Rust name if
// it is not rs_char_harm_<function>].
const MUTANTS = [
  ["spell_cooldown_start", "life", "(*r).spell = spell;", "(*r).spell = spell + 1;"],
  ["start_spell_recovery", "life", "if ms < 0 ||", "if ms < 1 ||"],
  ["spell_on_cooldown", "life", "(*r).spell == spell", "(*r).spell >= spell"],
  ["add_hp", "life", "if (*c).hp_text_timer >= 1.8 {", "if (*c).hp_text_timer >= 1.7 {"],
  ["add_ap", "life", "if new_ap < 0 {", "if new_ap < 5 {"],
  ["kill", "life", "(*c).death_move_sub = death_sub;", "(*c).death_move_sub = death_sub + 1;"],
  ["summon_return_lent_max_hp", "life", "if game_flags & GF_SINGLE_PLAYER != 0 && p == head {", "if p == head {"],
  ["on_death", "life", "(*c).flags &= !(CF_SUMMONLIKE | 0x400);", "(*c).flags &= !CF_SUMMONLIKE;"],
  ["on_death", "life", "cvtt(n as f64 * w(share) + 0.5)", "cvtt(n as f64 * w(share))", "death_xp"],
  ["on_death", "life", "if game_flags & GF_SINGLE_PLAYER != 0 || ", "if game_flags & GF_SINGLE_PLAYER == 0 || ", "summon_turns"],
  ["resurrect", "life", "(*c).obj_flags |= 1;", "(*c).obj_flags |= 3;"],
  ["status_effect_add", "status", "if ms > remain_ms {", "if ms >= 0 {"],
  ["status_effect_add", "status", "ST_CRIPPLE => 10,", "ST_CRIPPLE => 9,", "status_text"],
  ["status_effect_add_from_item", "status", "if !(fabsf(value) > fabsf((*s).value)) {", "if !(value > (*s).value) {"],
  ["status_effect_cure", "status", "(*s).spell == 0x22 || (*s).spell == 0x24", "(*s).spell == 0x22"],
  ["has_status", "status", "valid(addr_of!((*st(c, id)).timer))", "(*st(c, id)).kind != -1"],
  ["status_active", "status", "(*st(c, id)).kind != 2", "(*st(c, id)).kind != 1"],
  ["status_time_left", "status", "    0\n", "    1\n"],
  ["status_value", "status", "(*st(c, id)).value", "fabsf((*st(c, id)).value)"],
  ["status_set_1c", "status", ".value = value;", ".value = value + 1.0;"],
  ["status_set_8", "status", ".fx = fx;", ".fx = fx + 1;"],
  ["clear_all_effects", "status", "(*c).float_text_scale = 0.0;", ""],
  ["refresh_item_status_effects", "status", "status_effect_modifier(id, best);", "status_effect_modifier(id, best + 1);"],
  ["refresh_item_status_effects", "status", "if l > best {", "if l >= best {", "best_item"],
  ["update_status_effects", "status", "matches!(id, ST_INVISIBLE | ST_PARALYZE | ST_FIREWALL | ST_BLIZZARD)", "matches!(id, ST_INVISIBLE | ST_PARALYZE | ST_FIREWALL)"],
  ["update_status_effects", "status", "if !(v < 0.0) {", "if v < 0.0 {", "status_tick"],
  ["update_regen_and_status", "status", "if !((*c).ap < top) {", "if !((*c).ap < top - 1) {"],
  ["can_cast_spell", "life", ">= (*s).skill", "> (*s).skill + 0.1"],
  ["perform_spell_cast", "life", "|= 0x100; // fx_flags", "|= 0x200; // fx_flags"],
  ["play_flinch", "life", "(*c).combat.state = 0;", "(*c).combat.state = 1;"],
  ["get_hit_by_spell", "spell_hit", "if No_resist != 0 || !(roll <= h.mag) {", "if No_resist != 0 || !(roll < h.resistance) {"],
  ["get_hit_by_spell", "spell_hit", "char_harm_w_frand() <= h.resistance", "char_harm_w_frand() <= h.mag", "status_spell"],
  ["get_hit_by_spell", "spell_hit", "o.wince = 0x81;", "o.wince = 0x82;", "many_statuses"],
  ["get_hit_by_spell", "spell_hit", "if h.spell == 0x1a && fx != -1 {", "if fx != -1 {", "missile_spell"],
  ["get_hit_by_spell", "spell_hit", "o.use_resist = false;", "", "jade_breath"],
  ["get_hit_by_spell", "spell_hit", "o.count = 3;", "o.count = 4;", "dragon_breath"],
  ["get_hit_by_spell", "spell_hit", "o.use_resist = false;", "", "death_spell"],
  ["get_hit_by_spell", "spell_hit", "0x04 => 4.0,", "0x04 => 3.0,", "spell_level"],
  ["get_hit_by_spell", "spell_hit", "if !(gain < 20.0) {", "if gain < 20.0 {", "spell_case"],
  ["spell_apply_hit_effects", "spell_hit", "if ms as f32 > 0.0 {", "if ms as f32 > 3000.0 {"],
  ["spell_apply_hit_effects", "spell_hit", "SpellHit::f(h, 7), (*h).source", "SpellHit::f(h, 6), (*h).source", "apply_case"],
  ["spell_apply_hit_effects", "spell_hit", "} else if spell != 0x1a {", "} else {", "apply_fx"],
  ["is_badly_hurt", "stats", "|| rs_char_harm_has_status(c, ST_SLOW)", "|| rs_char_harm_has_status(c, ST_SLEEP)"],
  ["skill_allowed", "stats", "(*c).flags & CF_SUMMON == 0", "(*c).flags & CF_DEAD == 0"],
  ["get_skill", "stats", "skill < SKILL_SUMMON_GOLEM", "skill < SKILL_MAGIC_RESIST"],
  ["skill_equip_mod", "stats", "id = SKILL_AIMED_ATTACK;", "id = SKILL_DARK;"],
  ["resist_equip_bonus", "stats", "for i in 0..10 {", "for i in 0..9 {"],
  ["get_resistance", "stats", "if !(r > faith) {", "if r > faith {"],
  ["equip_bonus", "stats", "for j in 0..2 {", "for j in 0..1 {"],
  ["ap_regen_mult", "stats", "for i in 0..10 {", "for i in 1..10 {"],
  ["get_max_stat", "stats", "if v > 1 {", "if v > 2 {"],
  ["cmd_immortal", "stats", "c\"immortal\"", "c\"Immortal\""],
  ["cmd_health", "stats", "v >= 0.0 && v <= 1.0", "v >= 0.0 && v < 0.9"],
  ["cmd_kill_summon", "stats", "p != party_leader && ", ""],
  ["cmd_no_resist", "stats", "c\"No_resist\".as_ptr(), addr_of_mut!(No_resist)", "c\"No_resist\".as_ptr(), addr_of_mut!(Use_spell_ap)"],
  ["cmd_Spell_ap", "stats", "c\"Use_spell_ap\"", "c\"Use_Spell_ap\""],
];

const FILES = ["char_harm.rs", "glue.rs", ...readdirSync(join(rsSrc, "char_harm")).filter((f) => f.endsWith(".rs")).map((f) => `char_harm/${f}`)];
const run = (cmd, a, o = {}) => new Promise((ok) => {
  const p = spawn(cmd, a, o);
  let t = "";
  p.stdout.on("data", (d) => (t += d.toString("latin1")));
  p.stderr.on("data", (d) => (t += d.toString("latin1")));
  p.on("close", (code) => ok({ status: code, text: t }));
});
const rustLib = (root, lib) => run(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "char_harm_test", "--target", RUST_TARGET,
  "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, root]);

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_CHAR_HARM",
    "RUST_CHAR_HARM_CHECK", "CHAR_HARM_DIFFTEST"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = async (u, name) => {
  const obj = join(out, name);
  const r = await run(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj]);
  if (r.status) { console.error(`compile failed: ${u}\n${r.text}`); process.exit(1); }
  return obj;
};
const [unitObj, timeObj, glueObj, testObj, rr] = await Promise.all([
  compile(join(src, "game", "living_entity.cpp"), "living_entity.o"),
  compile(join(src, "vsdk", "timestamp.cpp"), "timestamp.o"),
  compile(join(src, "modern", "rust_char_harm.cpp"), "rust_char_harm.o"),
  compile(join(rsSrc, "char_harm", "difftest.cpp"), "difftest.o"),
  rustLib(join(rsSrc, "char_harm", "difftest_root.rs"), join(out, "libchar_harm.a")),
]);
if (rr.status) { console.error(`rustc failed\n${rr.text}`); process.exit(1); }

// The unit's definitions the test replaces.
const defined = (o) => (spawnSync(join(CLANG, "llvm-nm.exe"), ["--defined-only", o], { encoding: "latin1" }).stdout || "")
  .split(/\r?\n/).map((l) => /^\S+ [TDB] (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1]);
const mine = new Set(defined(testObj));
const clash = defined(unitObj).filter((n) => mine.has(n));
const rw = spawnSync(join(CLANG, "llvm-objcopy.exe"), [...clash.flatMap((n) => ["--redefine-sym", `${n}=unit_own_${n}`]), unitObj], { encoding: "latin1" });
if (rw.status) { console.error(`llvm-objcopy failed\n${rw.stdout}${rw.stderr}`); process.exit(1); }

const objs = [unitObj, timeObj, glueObj, testObj];
const linkArgs = (exe, extra, lib) => ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...extra, lib,
  "-Wl,--image-base,0x400000", "-Wl,-Xlink=-largeaddressaware:no", "-Wl,-Xlink=-highentropyva:no"];
const lib0 = join(out, "libchar_harm.a"), exe0 = join(out, "char_harm-difftest.exe");
const l0 = await run(join(CLANG, "clang++.exe"), [...linkArgs(exe0, ["-Wl,--no-demangle", "-Wl,--error-limit=0"], lib0)]);
const stubs = [...new Set([...l0.text.matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
const fns = stubs.filter((s) => s.startsWith("_Z")), data = stubs.filter((s) => !s.startsWith("_Z"));
writeFileSync(join(out, "stubs.s"), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\txorl %eax, %eax\n\tretq\n`).join("") +
  "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
const stubObj = join(out, "stubs.o");
const rs = spawnSync(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, "stubs.s"), "-o", stubObj], { encoding: "latin1" });
if (rs.status) { console.error(`stubs failed\n${rs.stdout}${rs.stderr}`); process.exit(1); }
const link = async (exe, lib) => {
  const l = await run(join(CLANG, "clang++.exe"), linkArgs(exe, [stubObj], lib));
  if (l.status) { console.error(`link failed\n${l.text}`); process.exit(1); }
};

const mut = opt("--mutate");
if (!mut) {
  await link(exe0, lib0);
  console.log(`built ${exe0} (${clash.length} of the unit's functions mocked, ${stubs.length} stubs)`);
  if (args.includes("--stubs")) console.log(stubs.join(" "));
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const r = spawnSync(exe0, [opt("--cases", "200000"), opt("--seed", "1"), opt("--only", "")], { stdio: "inherit" });
  console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s, exit ${r.status})`);
  process.exit(r.status === 0 ? 0 : 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => mut.split(",").includes(m[0]));
if (!list.length) { console.error(`no mutant for ${mut}; known: ${[...new Set(MUTANTS.map((m) => m[0]))].join(", ")}`); process.exit(2); }
const source = Object.fromEntries(FILES.map((f) => [f, readFileSync(join(rsSrc, f), "utf8").replace(/\r\n/g, "\n")]));
let missed = 0, next = 0;
async function worker(id) {
  const dir = join(out, `mutant${id}`);
  mkdirSync(join(dir, "char_harm"), { recursive: true });
  while (next < list.length) {
    const [fn, file, from, to, inner] = list[next++];
    const path = `char_harm/${file}.rs`, t = source[path];
    const def = t.search(new RegExp(`fn ${inner ?? `rs_char_harm_${fn}`}\\(`));
    const at = def < 0 ? -1 : t.indexOf(from, def);
    if (at < 0) { console.log(`mutant ${fn}${inner ? ` (${inner})` : ""}: its text was not found -> NOT CAUGHT`); missed++; continue; }
    for (const f of FILES) writeFileSync(join(dir, f), f === path ? t.slice(0, at) + to + t.slice(at + from.length) : source[f]);
    const lib = join(dir, "lib.a"), exe = join(dir, `char_harm-mutant${id}.exe`);
    const c = await rustLib(join(dir, "char_harm", "difftest_root.rs"), lib);
    if (c.status) { console.log(`mutant ${fn}: it does not compile -> NOT CAUGHT\n${c.text}`); missed++; continue; }
    await link(exe, lib);
    const cases = opt("--cases", "60000"), line = new RegExp(`^\\s+${fn}\\s+(\\d+) compared\\s+(\\d+) differences`, "m");
    let r = await run(exe, [cases, opt("--seed", "1")], { timeout: 60000 }), row = line.exec(r.text);
    // The fault ended the run inside a caller of the function: calls of the function alone then.
    if (!row) { r = await run(exe, [cases, opt("--seed", "1"), fn], { timeout: 60000 }); row = line.exec(r.text); }
    const crashed = !row && new RegExp(`rust char_harm: ${fn}(: the Rust left| differs)`).test(r.text);
    const caught = crashed || (row && Number(row[2]) > 0);
    if (!caught) missed++;
    console.log(`mutant ${fn}${inner ? ` (${inner})` : ""}: ${row ? `${row[2]} differences in ${row[1]} calls` : crashed ? "a difference, then a crash or a hang" : `no result (exit ${r.status})`} -> ${caught ? "caught" : "NOT CAUGHT"}`);
  }
}
await Promise.all(Array.from({ length: Number(opt("--jobs", "3")) }, (_, i) => worker(i)));
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
