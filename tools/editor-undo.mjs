// The script editor's undo in the running game (round 20, 2026-12-26; src/rust/notes/r20-editor.md): the agent's `editor` commands
// (src/rust/pathfinding/src/harness/editor.rs) on one level, through tools/editor-run.mjs, and the files they save compared byte for byte.
//
// usage: node tools/editor-undo.mjs --game DIR --exe NAME.exe --out DIR [--cases kinds,random,replay,all] [--seeds 1,2,3] [--n 150] [--percent 35]
//                                   [--kind K] SAVE[:LEVEL:SCRIPT] ...
//   kinds    each kind of action alone: Save, do, Save, undo, Save (= the first), redo, Save (= the second); one run
//   random   a sequence of N actions, undos and redos: after each undo and redo the state is compared with the one the history went through; one run a seed
//   replay   the same sequence, then Save, against a new process that does only the actions left standing, then Save: the files must be the same
//   all      the same sequence, then every step undone, then Save, against Save alone in a new process: the files must be the same
// SAVE, LEVEL and SCRIPT as in tools/editor-unchanged.mjs. DIR and NAME must say "editor".
import { readFileSync, writeFileSync, existsSync, mkdirSync, readdirSync, unlinkSync } from "node:fs";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), ".."), args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(`--${n}`); return i < 0 ? d : args.splice(i, 2)[1]; };
const game = opt("game"), exe = opt("exe"), out = resolve(opt("out", ".")), cases = opt("cases", "kinds,random,replay,all").split(","), kind = opt("kind", "");
const seeds = opt("seeds", "1,2,3").split(",").map(Number), n = opt("n", "150"), percent = opt("percent", "35");
if (!game || !exe || !args.length) { console.error("usage: see the head of this file"); process.exit(2); }
let bad = 0;
/** One process: the editor opened on the level, the commands, the end. Returns the agent's lines and the folder with the files. */
function run(spec, name, commands) {
  const [save, level, script = level] = spec.split(":"), dir = join(out, `${script ?? save.split("/").pop()}-${name}`); mkdirSync(dir, { recursive: true });
  for (const f of readdirSync(dir)) if (/\.(tbl|bak)$/i.test(f) || f === "agent.log") unlinkSync(join(dir, f));   // an earlier run's
  const sav = ["testsaves", "testsaves/playthrough", "testsaves/spots"].map((d) => `${d}/${save}.sav`).find((f) => existsSync(join(repo, f)));
  if (!sav) { console.error(`no save ${save}`); process.exit(2); }
  const lines = [`#save ${sav}`, "atframe 60", ...(level ? [`level ${level} ${script}`, "wait 4000"] : ["atframe 300"]), "poke 5fbfd8 81", "waitframes 30", ...commands.flatMap((c) => [c, "waitframes 10"]), "capture editor-undo-end", "waitframes 10"];
  const last = level ? 1200 : 900;
  writeFileSync(join(dir, "scenario.txt"), [...lines, `atframe ${last}`, ""].join("\n"));
  const r = spawnSync(process.execPath, [join(repo, "tools", "editor-run.mjs"), "--script", join(dir, "scenario.txt"), "--exe", exe, "--game", game, "--out", dir], { cwd: repo, encoding: "utf8" });
  const log = existsSync(join(dir, "agent.log")) ? readFileSync(join(dir, "agent.log"), "latin1").split(/\r?\n/).filter((l) => /^editor/.test(l)) : [];
  if (r.status !== 0 || !log.length) { console.log(`!! ${spec} ${name}: exit ${r.status}: ${(r.stdout + r.stderr).trim().split("\n").slice(-3).join(" / ")}`); bad++; }
  return { dir, log };
}
const files = (dir) => new Map(readdirSync(dir).filter((f) => /\.tbl$/i.test(f)).map((f) => [f.toLowerCase(), readFileSync(join(dir, f))]));
function same(title, a, b) {
  const [A, B] = [files(a), files(b)], diff = [];
  for (const f of new Set([...A.keys(), ...B.keys()])) {
    // a table no Save wrote is the packed one: only the script and tables both have can be compared here (the kinds case compares with the packed table)
    if (!A.has(f) || !B.has(f)) { if (/script/.test(f)) diff.push(`${f} missing`); continue; }
    if (!A.get(f).equals(B.get(f))) diff.push(f);
  }
  if (diff.length || !A.size) bad++;
  console.log(`${diff.length || !A.size ? "!!" : "ok"} ${title}: ${A.size} and ${B.size} files${diff.length ? `, DIFFERENT: ${diff}` : ", the same bytes"}`);
}
const show = (spec, log) => { for (const l of log) { if (/WRONG|differs|[1-9]\d* (different|wrong)|not hold [1-9]/.test(l)) { bad++; console.log(`!! ${l}`); } else console.log(`   ${l}`); } };
for (const spec of args) {
  console.log(`== ${spec}`);
  if (cases.includes("kinds")) show(spec, run(spec, "kinds", [`editor size`, `editor kinds ${seeds[0]} ${kind}`]).log);
  const plain = cases.includes("all") ? run(spec, "plain", ["editor save"]) : null;
  for (const s of seeds) {
    const seq = `${s} ${n} ${percent}`;
    if (cases.includes("random")) show(spec, run(spec, `random-${s}`, [`editor random ${seq}`]).log);
    if (cases.includes("replay")) {
      const a = run(spec, `undone-${s}`, [`editor survivors ${seq}`, "editor save", "editor steps"]), left = (/survivors: ([\d,]*)/.exec(a.log.join("\n")) ?? ["", ""])[1].split(",").filter(Boolean);
      const lines = []; for (let i = 0; i < left.length; i += 50) lines.push(`editor survived ${left.slice(i, i + 50).join(",")}`);
      same(`seed ${s}: ${left.length} actions left standing, against only those`, a.dir, run(spec, `replay-${s}`, [...lines, `editor replay ${seq}`, "editor save", "editor steps"]).dir);
    }
    if (cases.includes("all")) same(`seed ${s}: everything undone, against no action`, run(spec, `all-${s}`, [`editor survivors ${seq}`, "editor all undo", "editor save"]).dir, plain.dir);
  }
}
console.log(bad ? `${bad} WRONG` : "all right");
process.exit(bad ? 1 : 0);
