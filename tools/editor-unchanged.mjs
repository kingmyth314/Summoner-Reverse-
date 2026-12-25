// The script editor's no-edit check (round 17, 2026-12-25): a level loaded, saved without any edit, loaded from the saved files in a new process and saved
// again. Every value of the first files that differs from the packed source, and every value of the second that differs from the first, is listed.
//
// usage: node tools/editor-unchanged.mjs --game DIR --exe NAME.exe --out DIR [--seed N] [--wait MS] SAVE:LEVEL:SCRIPT ...
//        node tools/editor-unchanged.mjs --compare SOURCE SAVED        two files only, no run
// SAVE is a name in testsaves/ or testsaves/playthrough/ without .sav (it decides the party's level); LEVEL and SCRIPT are the agent command's
// ("sewer:sewer_v3"). The two tables are written too: their "changed" flags are set by poke, as nothing was edited. --wait: play before Save (4000).
// DIR must be an editor test folder (its name says "editor") without the loose files; the files a run writes there are moved to OUT/<script>/1 and /2.
// The dated copies the Save makes stay in DIR\data\editor-backups.
//
// Not listed: comments, blank lines, white space, the order of records, 1.0 for 1. "case" = only the case of a text differs; "round" = a number within
// half a unit of the last digit Save writes. Everything else is changed data.
import { readFileSync, writeFileSync, existsSync, mkdirSync, copyFileSync, unlinkSync, readdirSync } from "node:fs";
import { join, resolve, dirname, basename } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
import { openSync, readSync, closeSync } from "node:fs";
import { readDirectory } from "./vpp.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(`--${n}`); return i < 0 ? d : args.splice(i, 2)[1]; };

// ---- The comparison ----
const tokens = (s) => s.match(/"[^"]*"|[^\s,<>\[\]"]+/g) || [];
// A file as records: a map from "section / head" (numbered when repeated) to its statements [key, tokens].
export function records(text) {
  const out = new Map(); let section = "", cur = null, last = null;
  const open = (name) => { let k = name, n = 1; while (out.has(k)) k = `${name} (${++n})`; out.set(k, (cur = [])); };
  for (let line of text.replace(/\/\*[\s\S]*?\*\//g, "").split(/\r?\n/)) {
    line = line.replace(/^((?:[^"/]|"[^"]*"|\/(?!\/))*)\/\/.*$/, "$1").trim();
    if (!line) continue;
    const m = /^([$+#][^:"]*:?)\s*(.*)$/.exec(line);
    if (!m) { if (last) last[1].push(...tokens(line)); else { cur ?? open(section); cur.push((last = ["", tokens(line)])); } continue; }
    const key = m[1].replace(/\s*:$/, "").trim().toLowerCase(), v = tokens(m[2]);
    if (key.startsWith("#")) { section = `${key}${v.length ? " " + v.join(" ") : ""}`.toLowerCase(); open(section); last = null; continue; }
    if (/^\$(name|door|ambient|trigger)$/.test(key) || !cur) open(`${section} / ${key} ${(v[0] || "").toLowerCase()}`);
    cur.push((last = [key, v]));
  }
  return out;
}
const isNum = (t) => /^[-+]?(\d+\.?\d*|\.\d+)$/.test(t);
const digits = (t) => (t.split(".")[1] || "").length;
function kind(a, b) {
  if (a === b) return "";
  if (isNum(a) && isNum(b)) {
    const d = Math.abs(Number(a) - Number(b));
    return d < 1e-9 ? "" : d <= 0.5 * 10 ** -digits(b) + 1e-6 ? "round" : "DATA";
  }
  return a.toLowerCase() === b.toLowerCase() ? "case" : "DATA";
}
const RANK = { "": 0, round: 1, case: 2, DATA: 3 };
export function compare(a, b) {
  const A = records(a), B = records(b), rows = [];
  const show = (s) => (s ? `${s[0]} ${s[1].join(" ")}` : "(none)");
  for (const [k, sa] of A) {
    const sb = B.get(k);
    if (!sb) { rows.push(["DATA", k, "the record is gone"]); continue; }
    // the statements of one key in their order; a key that both have once or more is compared pairwise
    for (const key of new Set([...sa, ...sb].map((s) => s[0]))) {
      const xa = sa.filter((s) => s[0] === key), xb = sb.filter((s) => s[0] === key);
      for (let i = 0; i < Math.max(xa.length, xb.length); i++) {
        const p = xa[i], q = xb[i];
        let w = p && q && p[1].length === q[1].length ? "" : "DATA";
        if (!w) p[1].forEach((t, j) => { const x = kind(t, q[1][j]); if (RANK[x] > RANK[w]) w = x; });
        if (w) rows.push([w, k, `${show(p)} -> ${show(q)}`]);
      }
    }
  }
  for (const k of B.keys()) if (!A.has(k)) rows.push(["DATA", k, "a new record"]);
  return rows;
}
function report(title, a, b, all) {
  const rows = compare(a, b), n = (w) => rows.filter((r) => r[0] === w).length;
  console.log(`${title}: ${n("DATA")} changed, ${n("case")} case only, ${n("round")} rounded`);
  for (const r of rows) if (all || r[0] === "DATA") console.log(`  ${r.join(" | ")}`);
  return n("DATA");
}
if (args[0] === "--compare") process.exit(report("compare", readFileSync(args[1], "latin1"), readFileSync(args[2], "latin1"), true) ? 1 : 0);

// ---- The runs ----
const game = resolve(opt("game", "")), exe = opt("exe"), out = resolve(opt("out", "")), seed = opt("seed", "12345"), wait = opt("wait", "4000");
if (!exe || !args.length || !/editor/i.test(basename(game)) || !/editor/i.test(exe)) { console.error("usage: see the head of this file (DIR and NAME must say editor)"); process.exit(2); }
function packed(name) {
  for (const v of readdirSync(game).filter((f) => /\.vpp$/i.test(f))) {
    const e = readDirectory(join(game, v)).files.find((x) => x.name.toLowerCase() === name.toLowerCase());
    if (!e) continue;
    const fd = openSync(join(game, v), "r"), b = Buffer.alloc(e.size);
    try { readSync(fd, b, 0, e.size, e.offset); } finally { closeSync(fd); }
    return b.toString("latin1");
  }
  return null;
}
const SCENARIO = (level, script) => `atframe 60
level ${level} ${script}
wait ${wait}
poke 5fbfd8 81
waitframes 60
poke 255b4d8 1
poke 2563d88 1
click 186 421
wait 800
click 546 217
wait 3000
capture unchanged
info
party
atframe 1500
`;
let bad = 0;
for (const spec of args) {
  const [save, level, script = level] = spec.split(":"), dir = join(out, script), names = [`${script}_script.tbl`, `${level}.tbl`, "level_items.tbl"];
  const sav = ["testsaves", "testsaves/playthrough", "testsaves/spots"].map((d) => join(repo, d, `${save}.sav`)).find(existsSync);
  if (!sav) { console.error(`no save ${save}`); process.exit(2); }
  const inGame = () => readdirSync(game).filter((f) => names.some((n) => [n, `${n}.bak`].includes(f.toLowerCase()) || n.toLowerCase() === f.toLowerCase() || `${n}.bak`.toLowerCase() === f.toLowerCase()));
  if (inGame().length) { console.error(`in the way: ${inGame()}`); process.exit(1); }
  const texts = [names.map(packed)];
  for (const pass of [1, 2]) {
    const to = join(dir, String(pass)); mkdirSync(to, { recursive: true });
    if (pass === 2) for (const f of readdirSync(join(dir, "1")).filter((x) => /\.tbl$/i.test(x))) copyFileSync(join(dir, "1", f), join(game, f));
    const scn = join(dir, "scenario.txt"); writeFileSync(scn, SCENARIO(level, script));
    let r;
    try {
      r = spawnSync(process.execPath, [join(repo, "tools", "repro-run.mjs"), "--save", sav, "--script", scn, "--out", join(to, "trace.txt"), "--game", game,
        "--exe", exe, "--log", join(to, "agent.log"), "--seed", String(Number(seed) + pass - 1)], { cwd: repo, encoding: "utf8", timeout: 180000 });
      const bmp = join(game, "agent", "unchanged.bmp"); if (existsSync(bmp)) copyFileSync(bmp, join(to, "unchanged.bmp"));
    } finally {
      for (const f of inGame()) { if (/\.tbl$/i.test(f)) copyFileSync(join(game, f), join(to, f)); unlinkSync(join(game, f)); }
    }
    if (r.status !== 0) { console.log(`${script} pass ${pass}: exit ${r.status}\n${(r.stdout + r.stderr).trim().split("\n").slice(-4).join("\n")}`); bad++; break; }
    const have = readdirSync(to);
    texts.push(names.map((n) => { const f = have.find((x) => x.toLowerCase() === n.toLowerCase()); return f ? readFileSync(join(to, f), "latin1") : null; }));
  }
  names.forEach((n, i) => {
    for (const [p, title] of [[1, "source -> first Save"], [2, "first -> second Save"]]) {
      if (!texts[p]) continue;
      const [a, b] = [texts[p - 1][i], texts[p][i]];
      if (a === null || b === null) { console.log(`${script} ${n} ${title}: ${a === null ? "no source" : "not written"}`); bad++; continue; }
      bad += report(`${script} ${n} ${title}`, a, b, p === 2);
    }
  });
}
process.exit(bad ? 1 : 0);
