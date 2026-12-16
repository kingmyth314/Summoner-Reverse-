// The Rust harness check (src/rust/notes/harness.md, round 6, 2026-12-16): runs scenarios on one --rust exe with
// [Debug] RustHarness=0 (the C++ harness), 1 (the Rust harness) and 2 (the C++ harness, and the Rust trace of the same
// frames beside it), and compares:
//   - the traces of 0 and 1, byte for byte without "# cost" lines (and tools/trace-diff.mjs's verdict when they differ);
//   - the agent result logs (repro-run --log) of 0 and 1;
//   - the dual trace of 2 (<game>\agent\repro-statetrace.txt.rs) against the C++ trace of the same run.
// It runs the game: take the game lock (common rules) and pass the folder it gives.
//
// usage: node tools/rust-harness-difftest.mjs --out DIR --exe NAME [--game DIR] [--keys "0 1 2"] [--compare-only]
//            [--every N] SCENARIO... (each scenario's first lines name its save, as tools/repro/*.txt do)
// --compare-only: compare the runs already in DIR. Exit 1 when anything differs.
// Mutants (the check's acceptance): src/rust/pathfinding/src/harness/mutants.mjs, in a scratch build.
import { readFileSync, writeFileSync, existsSync, copyFileSync, unlinkSync, mkdirSync } from "node:fs";
import { join, resolve, dirname, basename } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(`--${n}`); return i >= 0 ? args[i + 1] : d; };
const flag = (n) => args.includes(`--${n}`);
const valued = new Set(["--out", "--exe", "--game", "--keys", "--every"]);
const scenarios = args.filter((a, i) => !a.startsWith("--") && !valued.has(args[i - 1]));
const out = opt("out"), exe = opt("exe"), game = resolve(opt("game", process.env.SUMMONER_GAME || join(repo, "Summoner")));
const keys = opt("keys", "0 1 2").split(/\s+/).filter(Boolean);
if (!out || (!exe && !flag("compare-only"))) {
  console.error("usage: node tools/rust-harness-difftest.mjs --out DIR --exe NAME [--game DIR] [--keys \"0 1 2\"] [--compare-only] SCENARIO...");
  process.exit(2);
}
mkdirSync(out, { recursive: true });
const nameOf = (s) => basename(s).replace(/\.txt$/, "");

if (!flag("compare-only")) {
  for (const s of scenarios) {
    const text = readFileSync(s, "latin1");
    const save = /testsaves\/[^\s,)]*\.sav/.exec(text.split("\n").slice(0, 3).join("\n"));
    if (!save) { console.error(`${s}: no save named in its first lines`); continue; }
    for (const k of keys) {
      const n = nameOf(s), tmp = join(out, `${n}.k${k}.scen.txt`);
      writeFileSync(tmp, `${text}\n#ini Debug RustHarness=${k}\n`, "latin1");
      const a = ["tools/repro-run.mjs", "--game", game, "--exe", exe, "--save", save[0], "--script", tmp,
        "--out", join(out, `${n}.k${k}.txt`), "--log", join(out, `${n}.k${k}.log`)];
      if (opt("every")) a.push("--every", opt("every"));
      const r = spawnSync(process.execPath, a, { cwd: repo, encoding: "latin1" });
      console.log(`${n} key ${k}: exit ${r.status}`);
      const rs = join(game, "agent", "repro-statetrace.txt.rs");
      if (existsSync(rs)) { copyFileSync(rs, join(out, `${n}.k${k}.rs.txt`)); unlinkSync(rs); }
      const sf = join(game, "summonerfix.log");
      if (existsSync(sf)) copyFileSync(sf, join(out, `${n}.k${k}.summonerfix.log`));
    }
  }
}

const read = (f) => (existsSync(f) ? readFileSync(f, "latin1").split("\n").filter((l) => !l.startsWith("# cost")).join("\n") : null);
let bad = 0;
const names = scenarios.length ? scenarios.map(nameOf)
  : [...new Set(spawnSync("cmd", ["/c", "dir", "/b", out], { encoding: "latin1" }).stdout.split(/\r?\n/)
      .filter((f) => /\.k0\.txt$/.test(f)).map((f) => f.replace(/\.k0\.txt$/, "")))];
for (const n of names) {
  const f = (k, ext = "txt") => join(out, `${n}.k${k}.${ext}`);
  const t0 = read(f(0)), t1 = read(f(1)), t2 = read(f(2)), rs = read(f(2, "rs.txt"));
  const l0 = read(f(0, "log")), l1 = read(f(1, "log"));
  const parts = [];
  if (t0 !== null && t1 !== null) {
    if (t0 === t1) parts.push(`trace 0=1 (${t0.split("\n").filter((l) => l.startsWith("F ")).length} frames)`);
    else {
      const d = spawnSync(process.execPath, [join(repo, "tools", "trace-diff.mjs"), f(0), f(1)], { encoding: "latin1" });
      parts.push(`TRACE 0!=1: ${(d.stdout || "").split("\n")[0]}`);
      bad++;
    }
  }
  if (l0 !== null && l1 !== null) {
    const mask = (s) => s.replace(/\b[0-9A-Fa-f]{16}\b/g, "PTR");
    if (mask(l0) === mask(l1)) parts.push("log 0=1");
    else { parts.push("LOG 0!=1"); bad++; }
  }
  if (t2 !== null && rs !== null) {
    if (t2 === rs) parts.push("dual identical");
    else {
      const a = t2.split("\n"), b = rs.split("\n");
      let i = 0;
      while (i < a.length && a[i] === b[i]) i++;
      parts.push(`DUAL differs at line ${i + 1}: C++ "${(a[i] || "").slice(0, 80)}" Rust "${(b[i] || "").slice(0, 80)}"`);
      bad++;
    }
  }
  // the Rust side's complaints (a field read with no case, an expansion that differs, the table check)
  for (const k of ["1", "2"]) {
    const s = read(f(k, "summonerfix.log"));
    const c = s === null ? [] : s.split("\n").filter((l) => /rust harness: (field|frame expansion differs|the field table)/.test(l));
    if (s !== null) parts.push(`key ${k} log: ${c.length ? "COMPLAINTS " + c.length + ": " + c[0].slice(0, 120) : "no complaint"}`);
    if (c.length) bad++;
  }
  console.log(`${n}: ${parts.join("; ")}`);
}
process.exit(bad ? 1 : 0);
