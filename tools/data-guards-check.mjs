// data-guards-check.mjs: the guards of the data move change nothing while their groups are off (round 13, 2026-12-21;
// src/rust/notes/data-move.md). For every unit whose source differs from REV it preprocesses the old and the new source under each
// build's define set and compares the token streams (whitespace runs count as one space): the clang builds plain, settled, --rust,
// --rust-check, --retire (every module) and --config fixed (64-bit), and VC6's shipped, fixed and experimental. Equal streams compile to
// the same object; only the debug information's line numbers can move (__LINE__ would show here: it is expanded).
//
// usage: node tools/data-guards-check.mjs [REV] [--units RE] [--jobs N]     (REV: default HEAD; needs CLANG_DIR and VC6_DIR)
import { readFileSync, writeFileSync, mkdtempSync, unlinkSync, rmdirSync } from "node:fs";
import { execFileSync, spawn } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { tmpdir } from "node:os";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), ".."), args = process.argv.slice(2);
const opt = (n) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : null; };
const rev = args.find((a, i) => !a.startsWith("--") && !["--units", "--jobs"].includes(args[i - 1])) || "HEAD";
const unitRe = opt("--units") ? new RegExp(opt("--units")) : null, jobs = Number(opt("--jobs") || 4);
const lb = readFileSync(join(repo, "tools", "link-build.mjs"), "latin1");
const MODULES = JSON.parse(/const RUST_MODULES = (\[[^\]]*\])/.exec(lb)[1]);
const RETIRED = [...lb.matchAll(/bodiesOnly\("(\w+)"/g)].map((m) => `RUST_${m[1]}_RETIRED`).concat([...lb.matchAll(/define: "(RUST_\w+_RETIRED)"/g)].map((m) => m[1]));
const EXP = ["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD"], R = MODULES.map((m) => "RUST_" + m);
const SETS = [
  ["plain", "clang", EXP], ["settled", "clang", [...EXP, "SETTLE_UNINIT"]], ["--rust", "clang", [...EXP, ...R]],
  ["--rust-check", "clang", [...EXP, ...R, ...R.map((d) => d + "_CHECK")]], ["--retire all", "clang", [...EXP, ...R, ...RETIRED]],
  ["fixed", "clang", ["FIXED_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD"]],
  ["VC6 shipped", "vc6", []], ["VC6 fixed", "vc6", ["FIXED_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL"]], ["VC6 experimental", "vc6", ["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL"]],
];
const src = join(repo, "src", "decomp"), inc = [join(src, "include"), join(src, "include", "vsdk")], VC = process.env.VC6_DIR, CLANG = process.env.CLANG_DIR;
const changed = execFileSync("git", ["diff", "--name-only", rev, "--", "src/decomp/game", "src/decomp/vsdk"], { cwd: repo, encoding: "latin1" }).split(/\r?\n/).filter((f) => /\.cpp$/.test(f) && (!unitRe || unitRe.test(f)));
const vc6Flags = new Map(readFileSync(join(src, "vc6-flags.txt"), "latin1").split(/\r?\n/).filter((l) => l && !l.startsWith("#")).map((l) => [l.slice(0, l.indexOf(" ")), l.slice(l.indexOf(" ") + 1).trim()]));
const tmp = mkdtempSync(join(tmpdir(), "dgc-")), made = [];
const run = (exe, argv, env) => new Promise((ok) => { const p = spawn(exe, argv, { env, maxBuffer: 1 << 28 }); let o = "", e = ""; p.stdout.on("data", (d) => (o += d)); p.stderr.on("data", (d) => (e += d)); p.on("close", (c) => ok({ o, e, c })); });
const norm = (t) => t.replace(/^#line.*$|^#pragma.*$/gm, "").replace(/\s+/g, " ").trim();
async function pp(file, unit, [, kind, defs]) {
  if (kind === "clang") return run(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-fms-extensions", "-std=c++14", "-E", "-P", "-D_MT", "-D_WIN32", "-DWIN32", ...defs.map((d) => "-D" + d), "-iquote", dirname(join(src, unit)), ...inc.flatMap((i) => ["-I", i]), file]);
  const f = (vc6Flags.get(unit.replace(/^src\/decomp\//, "")) ?? "/O2 /GX /MT").split(/\s+/);
  return run(join(VC, "BIN", "CL.EXE"), ["/nologo", "/EP", ...f, ...defs.map((d) => "/D" + d), "/I" + dirname(join(src, unit)), file], { ...process.env, INCLUDE: `${inc[0]};${join(VC, "INCLUDE")}`, PATH: `${join(VC, "BIN")};${process.env.PATH}` });
}
let bad = 0, n = 0; const tasks = [];
for (const f of changed) {
  const unit = f, old = join(tmp, "old_" + f.replace(/[\/\\]/g, "_")), now = join(repo, f);
  writeFileSync(old, execFileSync("git", ["show", `${rev}:${f}`], { cwd: repo, encoding: "latin1", maxBuffer: 1 << 28 }), "latin1"); made.push(old);
  for (const set of SETS) tasks.push(async () => {
    const [a, b] = await Promise.all([pp(old, unit, set), pp(now, unit, set)]); n++;
    if (a.c || b.c) { bad++; console.log(`FAILED      ${f} [${set[0]}]: ${(a.c ? a.e : b.e).split("\n").find((l) => /error/i.test(l)) || "exit " + (a.c || b.c)}`); return; }
    if (norm(a.o) !== norm(b.o)) { bad++; const x = norm(a.o), y = norm(b.o); let i = 0; while (x[i] === y[i]) i++; console.log(`DIFFERENT   ${f} [${set[0]}]: at ... ${y.slice(Math.max(0, i - 60), i + 80)}`); }
  });
}
await Promise.all(Array.from({ length: jobs }, async () => { while (tasks.length) await tasks.shift()(); }));
for (const m of made) unlinkSync(m); rmdirSync(tmp);
console.log(`${changed.length} units against ${rev}, ${SETS.length} define sets: ${n - bad} of ${n} preprocess to the same tokens${bad ? `, ${bad} not` : ""}`);
process.exit(bad || !n ? 1 : 0);
