// Every level of the script editor's list opened from the list, edited, undone and saved (round 20, 2026-12-26; src/rust/notes/r20-editor.md).
//
// usage: node tools/editor-levels.mjs --game DIR --exe NAME.exe --out DIR [--group 8] [--only SCRIPT,SCRIPT] [--save SAVE]
// One process opens a group of levels one after the other with the agent's `editor open SCRIPT yes`. In each: one kind of action alone (Save, do,
// undo, redo, each saved and compared), a random sequence with undo and redo (each state compared), everything undone, Save. The saved script is
// the same, byte for byte, as a Save before the first action. (What such a Save changes against the packed script, positions that the game puts on the
// ground when it reads the level for one, is round 17's matter: tools/editor-unchanged.mjs; the list goes to DIR/against-packed.txt.) A level where the process ends, or that does
// not open the editor, is named and the group goes on after it.
import { readFileSync, writeFileSync, existsSync, mkdirSync, readdirSync, unlinkSync, openSync, readSync, closeSync } from "node:fs";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
import { readDirectory } from "./vpp.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), ".."), args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(`--${n}`); return i < 0 ? d : args.splice(i, 2)[1]; };
const game = opt("game"), exe = opt("exe"), out = resolve(opt("out", ".")), group = Number(opt("group", "8")), only = opt("only", ""), save = opt("save", "testsaves/playthrough/pt-01-masad-after-barbarian.sav");
if (!game || !exe) { console.error("usage: see the head of this file"); process.exit(2); }
function packed(name) {
  for (const v of readdirSync(game).filter((f) => /\.vpp$/i.test(f))) {
    const e = readDirectory(join(game, v)).files.find((x) => x.name.toLowerCase() === name.toLowerCase());
    if (!e) continue;
    const fd = openSync(join(game, v), "r"), b = Buffer.alloc(e.size);
    try { readSync(fd, b, 0, e.size, e.offset); } finally { closeSync(fd); }
    return b;
  }
  return null;
}
function run(name, lines, last) {
  const dir = join(out, name); mkdirSync(dir, { recursive: true });
  for (const f of readdirSync(dir)) if (/\.(tbl|bak)$/i.test(f) || f === "agent.log") unlinkSync(join(dir, f));
  writeFileSync(join(dir, "scenario.txt"), [`#save ${save}`, "atframe 60", ...lines, `atframe ${last}`, ""].join("\n"));
  const r = spawnSync(process.execPath, [join(repo, "tools", "editor-run.mjs"), "--script", join(dir, "scenario.txt"), "--exe", exe, "--game", game, "--out", dir, "--limit", "600"], { cwd: repo, encoding: "utf8" });
  const read = (f) => existsSync(join(dir, f)) ? readFileSync(join(dir, f), "latin1") : "";
  return { dir, status: r.status, log: read("agent.log").split(/\r?\n/), text: r.stdout + r.stderr };
}
const list = [];
for (const from of [0, 50, 100, 150]) for (const l of run("list", ["poke 5fbfd8 81", "waitframes 10", `editor levels ${from} 50`, "waitframes 5"], 200).log) { const m = /^editor level: (.*?) \| (.*?) \| (.*)$/.exec(l); if (m) list.push({ level: m[1], script: m[2], row: m[3] }); }
console.log(`${list.length} rows, ${list.filter((e) => /cannot be opened/.test(e.row)).length} that cannot be opened`);
writeFileSync(join(out, "rows.txt"), list.map((e) => `${e.level} | ${e.script} | ${e.row}`).join("\n") + "\n");
let todo = list.filter((e) => e.script && !/cannot be opened/.test(e.row) && (!only || only.toLowerCase().split(",").includes(e.script.toLowerCase()))), bad = 0, good = 0;
const snapped = [];
while (todo.length) {
  const now = todo.slice(0, group), name = `from-${now[0].script}`;
  const lines = ["poke 5fbfd8 81", "waitframes 10", ...now.flatMap((e, i) => [`editor open ${e.script} yes`, "wait 5000", "info", "editor status", "editor save", "editor kinds 1 navpoint", "waitframes 5", `editor random ${i + 1} 30 35`, "waitframes 5", "editor all undo", "waitframes 5", "editor save", "waitframes 5", `capture lv-${e.script}`, "waitframes 5"])];
  const r = run(name, lines, 200 + now.length * 420), log = r.log;
  let done = 0;
  for (const e of now) {
    const a = log.findIndex((l) => l.startsWith("editor open: ") && l.toLowerCase().startsWith(`editor open: ${e.script.toLowerCase()} `) || l.toLowerCase() === `editor open: ${e.script.toLowerCase()}`);
    if (a < 0) break;
    const b = log.findIndex((l, i) => i > a && l.startsWith("editor open: ")), part = log.slice(a, b < 0 ? log.length : b), saves = part.filter((l) => l.startsWith("editor save: ")).map((l) => l.split(";")[0]), saved = saves[1];
    if (!saved && r.status !== 0) break;
    const wrong = part.filter((l) => /^editor/.test(l) && (/WRONG|differs|[1-9]\d* (different|wrong)|wrong [1-9]|not open|no window|no such/.test(l)));
    const file = readdirSync(r.dir).find((f) => f.toLowerCase() === `${e.script.toLowerCase()}_script.tbl`);
    let cmp = "no file";
    if (file) {
      const src = join(r.dir, `packed-${file}`.replace(/\.tbl$/i, ".txt")); writeFileSync(src, packed(file) ?? "");
      cmp = spawnSync(process.execPath, [join(repo, "tools", "editor-unchanged.mjs"), "--compare", src, join(r.dir, file)], { encoding: "utf8" }).stdout.trim().split("\n").filter((l, i) => !i || /DATA/.test(l)).slice(0, 4).join(" / ");
    }
    const ok = !wrong.length && saved && saved === saves[0] && saved.toLowerCase().includes(`${e.script.toLowerCase()}_script.tbl`);
    if (ok && !/: 0 changed/.test(cmp)) snapped.push(`${e.script}: ${cmp}`);
    ok ? good++ : bad++;
    if (!ok) console.log(`!! ${e.level} ${e.script}: ${saves.join(" then ")}; ${wrong.concat(saved ? [] : ["not saved"]).join(" / ").slice(0, 600)}`);
    done++;
  }
  if (done < now.length) {
    const e = now[done]; bad++; done++;
    console.log(`!! ${e.level} ${e.script}: the run ended here (exit ${r.status}): ${r.text.trim().split("\n").slice(-2).join(" / ").slice(0, 300)}`);
  }
  todo = todo.slice(done);
}
writeFileSync(join(out, "against-packed.txt"), snapped.join("\n") + "\n");
console.log(`${good} levels opened, edited, undone and saved as before the edits; ${bad} wrong`);
process.exit(bad ? 1 : 0);
