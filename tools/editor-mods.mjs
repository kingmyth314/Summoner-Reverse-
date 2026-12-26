// The script editor's Save into a mod, in the running game (round 20, 2026-12-26; src/rust/notes/r20-editor.md): mouse, keys and the agent's `editor`
// commands through tools/editor-run.mjs; what lies in the mod and in the game's folder afterwards is compared byte for byte with plain Saves.
//
// usage: node tools/editor-mods.mjs --game DIR --exe NAME.exe --out DIR [--cases LIST] [--ini "SECTION KEY=VALUE;..."]
//   The mods are made here from what the first runs save. DIR/mods is moved into the case's folder under --out after each run; a folder `mods` that is
//   there before the first run stops the tool. Nothing is deleted. DIR and NAME must say "editor". For one level (masad), about 15 s a case.
import { readFileSync, writeFileSync, existsSync, mkdirSync, readdirSync, renameSync, chmodSync } from "node:fs";
import { join, resolve, dirname, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync, execFileSync } from "node:child_process";
import { makeVpp } from "./mods-test.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), ".."), args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(`--${n}`); return i < 0 ? d : args.splice(i, 2)[1]; };
const game = opt("game"), exe = opt("exe"), out = resolve(opt("out", ".")), only = opt("cases", "").split(",").filter(Boolean), moreIni = opt("ini", "").split(";").filter(Boolean);
if (!game || !exe || !/editor/i.test(game) || !/editor/i.test(exe)) { console.error("usage: see the head of this file"); process.exit(2); }
const mods = join(game, "mods");
if (existsSync(mods)) { console.error(`${mods} is there already: move it away first`); process.exit(2); }
let bad = 0;
const check = (ok, what) => { if (!ok) bad++; console.log(`${ok ? "ok" : "!!"} ${what}`); };
const SAVE = "testsaves/playthrough/pt-01-masad-after-barbarian.sav", TABLES = ["masad_script.tbl", "masad.tbl", "level_items.tbl"];
const E1 = ["editor do navpoint 5 3", "editor do ambient 1 4", "editor do item 1 4"], E2 = ["editor do navpoint 7 1", "editor do ambient 2 2", "editor do item 3 7"];
const OPEN = ["poke 5fbfd8 81", "wait 800"], AGAIN = ["poke 5fbfd8 01", "wait 300", "level masad masad", "wait 5000", ...OPEN];
// the Save window: its buttons, and Yes and No of a dialog with that many lines of text
const SAVEW = "click 186 421", SAVE_OK = "click 546 217", CHANGE = "click 602 238", W = "wait 400";
const walk = (d) => existsSync(d) ? readdirSync(d, { withFileTypes: true }).flatMap((e) => e.isDirectory() ? walk(join(d, e.name)) : [join(d, e.name)]) : [];

/** One run. `make`: mod folder -> file -> bytes. Returns the agent's lines, the files in the game's folder and in the mods. */
function run(name, { make = {}, active = null, lines, before, after, ini = [] }) {
  const dir = join(out, `${name}-${Date.now()}`), stage = join(dir, "stage"); mkdirSync(stage, { recursive: true });
  for (const [m, files] of Object.entries(make)) { mkdirSync(join(stage, m), { recursive: true }); for (const [f, b] of Object.entries(files)) writeFileSync(join(stage, m, f), b); }
  if (Object.keys(make).length) renameSync(stage, mods);
  before?.(mods);
  const head = [`#save ${SAVE}`, ...(active ? ["#ini Mods Enabled=1", `#ini Mods Active=${active.join("|")}`] : []), ...[...moreIni, ...ini].map((i) => `#ini ${i}`)];
  const all = ["atframe 60", ...OPEN, ...lines.flat(9)], ms = all.reduce((n, l) => n + (/^wait (\d+)/.exec(l)?.[1] | 0), 0);
  writeFileSync(join(dir, "scenario.txt"), [...head, ...all, `atframe ${Math.round(400 + ms * 0.062 + all.length * 6)}`, ""].join("\n"));
  const r = spawnSync(process.execPath, [join(repo, "tools", "editor-run.mjs"), "--script", join(dir, "scenario.txt"), "--exe", exe, "--game", game, "--out", dir], { cwd: repo, encoding: "utf8" });
  after?.(mods);
  if (existsSync(mods)) renameSync(mods, join(dir, "mods"));
  // the agent's answers, and what the game's own log says (it is new at each start)
  const log = [join(dir, "agent.log"), join(game, "summonerfix.log")].flatMap((f) => existsSync(f) ? readFileSync(f, "latin1").split(/\r?\n/) : []).filter((l) => /^editor|agent: modfile/.test(l));
  if (r.status !== 0 || !log.length) check(false, `${name}: exit ${r.status}: ${(r.stdout + r.stderr).trim().split("\n").slice(-3).join(" / ")}`);
  const read = (l, base) => Object.fromEntries(l.map((f) => [relative(base, f).replaceAll("\\", "/"), readFileSync(f)]));
  return { name, dir, log, game: read(readdirSync(dir).filter((f) => /\.(tbl|bak|int)$/i.test(f)).map((f) => join(dir, f)), dir), mods: read(walk(join(dir, "mods")), join(dir, "mods")) };
}
const same = (a, b) => a !== undefined && b !== undefined && a.equals(b);
const names = (o) => Object.keys(o).sort().join(" ");
const three = (r, at, ref, what) => check(TABLES.every((t) => same(r[at === "" ? "game" : "mods"][at + t], ref.game[t])), `${r.name}: ${what}`);
const has = (r, re, what) => check(r.log.some((l) => re.test(l)), `${r.name}: ${what}${r.log.some((l) => re.test(l)) ? "" : `\n     ${r.log.join("\n     ")}`}`);
const wanted = (c) => !only.length || only.includes(c);
const pick = (o) => Object.fromEntries(TABLES.map((t) => [t, o.game[t]]));

// References: plain Saves into the game's folder.
const P1 = run("plain1", { lines: [E1, "editor save"] }), P2 = run("plain2", { lines: [E1, "editor save", AGAIN, E2, "editor save"] });
check(TABLES.every((t) => P1.game[t] && P2.game[t]) && !same(P1.game[TABLES[0]], P2.game[TABLES[0]]), "references: both write the script and the two tables");

if (wanted("new")) {   // everything with the mouse: a new mod, its name typed, Yes to turning it on
  const type = [..."MY MOD"].flatMap((c) => [`key ${c === " " ? "Space" : c}`, "wait 80"]);
  const r = run("new", { lines: [E1, SAVEW, W, "capture n1-window", W, CHANGE, W, "capture n2-list", W, "click 480 268", W, type, "capture n3-typed", W, "key Enter", W, "capture n4-chosen", W, SAVE_OK, "wait 900",
    "capture n5-question", W, "editor status", "click 606 453", W, "editor place", "capture n6-after", W] });
  const m = Object.keys(r.mods).find((f) => /mod\.txt$/.test(f))?.replace(/mod\.txt$/, "") ?? "?/";
  check(/^my mod\/$/i.test(m) && names(r.mods) === [...TABLES, "mod.txt"].map((f) => m + f).sort().join(" "), `new: the mod has its three files and mod.txt (${names(r.mods)})`);
  three(r, m, P1, "the same bytes as a Save into the game's folder");
  check(names(r.game) === "", `new: nothing in the game's folder (${names(r.game)})`);
  has(r, /mods true \["my mod"\]/i, "Yes turned it on"); has(r, /unsaved \[0, 0, 0, 0\]/, "nothing is unsaved");
}
if (wanted("running")) {   // the open files come from a running mod: suggested, saved into, seen by Load and in the level
  const r = run("running", { make: { A: pick(P1) }, active: ["A"], lines: [E2, SAVEW, W, "editor place", "capture r1-window", W, SAVE_OK, "wait 900", "capture r2-saved", W, "editor place", "editor save", AGAIN, "editor save", "modfile masad_script.tbl"] });
  has(r, /place: \(Mod\("A"\), Some\("masad_script.tbl"\)\)/, "suggested, with the file that did it");
  three(r, "A/", P2, "the same bytes as with the files in the game's folder"); check(names(r.game) === "", "running: nothing in the game's folder");
  const h = r.log.filter((l) => /^editor save/.test(l)).map((l) => l.split(";")[0]);
  check(h.length === 2 && h[0] === h[1], "running: entering the level again shows the saved script");
}
if (wanted("name")) {   // names that are no folder's name, typed: a message, and no mod
  const press = (s) => [...s].flatMap((c) => [`key ${c}`, "wait 80"]), choose = "click 582 285", ok = "click 640 441";
  const r = run("name", { make: { A: { "masad_script.tbl": P1.game["masad_script.tbl"] } }, lines: [E1, SAVEW, W, CHANGE, W, "click 300 103", W, choose, W, "capture a1-empty", W, "key Enter", W, "click 480 268", W, press("CON"), choose, W, "capture a2-con", W, "key Enter", W,
    ["Backspace", "Backspace", "Backspace"].flatMap((k) => [`key ${k}`, "wait 80"]), press("A"), choose, W, "capture a3-there", W, "editor place", "editor status"] });
  check(names(r.mods) === "A/masad_script.tbl" && names(r.game) === "", "name: no mod and no file is made"); has(r, /place: \(Game, None\) choice None/, "none is chosen");
}
if (wanted("packed")) {   // the mod's files are in its archive: the loose ones beside it win
  const r = run("packed", { make: { A: { "a.vpp": makeVpp(TABLES.map((t) => [t, P1.game[t]])) } }, active: ["A"], lines: [E2, "editor save", AGAIN, "editor save"] });
  three(r, "A/", P2, "loose files beside the archive"); check(names(r.game) === "", "packed: nothing in the game's folder");
  const h = r.log.filter((l) => /^editor save/.test(l)).map((l) => l.split(";")[0]); check(h.length === 2 && h[0] === h[1], "packed: the game reads the loose ones");
}
// A mod whose level_items.tbl also changes another level: its text must stay in the mod and must not come into the game's folder.
const other = Buffer.from(P1.game["level_items.tbl"].toString("latin1").replace("#Level:", "// of the mod\r\n#Level:"), "latin1");
if (wanted("game")) {
  const r = run("game", { make: { A: { ...pick(P1), "level_items.tbl": other } }, active: ["A"], lines: [E2, "editor place game", SAVEW, W, "capture g1-window", W, SAVE_OK, "wait 900", "capture g2-hidden", W] });
  three(r, "", P2, "into the game's folder although a mod runs: made from the game's own tables");
  check(same(r.mods["A/level_items.tbl"], other) && same(r.mods["A/masad_script.tbl"], P1.game["masad_script.tbl"]), "game: the mod is as it was");
}
if (wanted("later")) {   // two mods: a later one has the script too
  const r = run("later", { make: { A: { ...pick(P1), "level_items.tbl": other }, B: { "masad_script.tbl": P1.game["masad_script.tbl"] } }, active: ["A", "B"], lines: [E2, SAVEW, W, "editor place", "capture l0-window", W, "editor place mod A", W, "capture l1-window", W, SAVE_OK, "wait 900", "capture l2-replace", W, "click 606 453", "wait 900",
    "capture l3-hidden", W, "modfile masad_script.tbl"] });
  has(r, /place: \(Mod\("B"\), Some/, "the winning mod is suggested"); has(r, /masad_script.tbl: from B/, "B's script still wins");
  check(same(r.mods["A/masad_script.tbl"], P2.game["masad_script.tbl"]) && same(r.mods["B/masad_script.tbl"], P1.game["masad_script.tbl"]), "later: into A as chosen, B alone");
  check(r.mods["A/level_items.tbl"]?.toString("latin1").includes("// of the mod\r\n"), "later: the rest of A's table stays");
}
if (wanted("off")) {   // a mod that does not run and has the script: asked, No does nothing, Yes replaces; Load asks before the older script comes back
  const old = Buffer.from("old\r\n#End\r\n"), lines = [E1, "editor place mod A", SAVEW, W, SAVE_OK, W, "capture o1-replace", W];
  const make = { A: { "masad_script.tbl": old, "level_items.tbl": other } };
  const no = run("off-no", { make, lines: [lines, "click 671 453", W, "editor status", "capture o2-no", W] });
  check(same(no.mods["A/masad_script.tbl"], old) && names(no.mods) === "A/level_items.tbl A/masad_script.tbl", "off: No replaces nothing"); has(no, /unsaved \[1, 1, 1, 0\]/, "all still unsaved after No");
  const yes = run("off-yes", { make, lines: [lines, "click 606 453", "wait 900", "capture o3-turn-on", W, "click 671 453", W, "editor place", "click 236 422", W, "click 338 146", W, "click 546 242", W, "capture o4-load", W] });
  check(TABLES.slice(0, 2).every((t) => same(yes.mods["A/" + t], P1.game[t])), "off-yes: the script and the sounds as in the game's folder");
  const li = yes.mods["A/level_items.tbl"]?.toString("latin1") ?? ""; check(li.includes("// of the mod\r\n") && li.replace("// of the mod\r\n", "") === P1.game["level_items.tbl"].toString("latin1"), "off-yes: the items are written into the mod's own table"); has(yes, /mods false \[\]/, "No to turning it on leaves it off");
}
if (wanted("refused")) {   // nothing half written, the changes stay unsaved
  const alike = (r, make, what) => { check(names(r.game) === "" && Object.entries(make.A).every(([f, b]) => same(r.mods[`A/${f}`], b)) && Object.keys(r.mods).filter((f) => f.startsWith("A/")).length === Object.keys(make.A).length, `${r.name}: ${what}: the mod is as it was`); has(r, /unsaved \[1, 1, 1, 0\]/, `${what}: still unsaved`); };
  const lines = [E2, "editor place mod A", "editor save", W, "capture f-message", W, "editor status"], tables = pick(P1);
  const broken = { A: { ...tables, "x.vpp": Buffer.from("no archive") } }; alike(run("broken", { make: broken, active: ["A"], lines }), broken, "a mod that is left out");
  const m = { A: tables }, item = join("A", "level_items.tbl");
  alike(run("protected", { make: m, active: ["A"], lines, before: (d) => chmodSync(join(d, item), 0o444), after: (d) => chmodSync(join(d, item), 0o666) }), m, "a write-protected file");
  const acl = (d, ...a) => execFileSync("icacls", [join(d, "A"), ...a], { stdio: "ignore" }), me = process.env.USERNAME;
  alike(run("folder", { make: m, active: ["A"], lines, before: (d) => acl(d, "/deny", `${me}:(OI)(CI)(WD,AD,DC)`), after: (d) => acl(d, "/remove:d", me) }), m, "a folder without the right to write");
}
console.log(bad ? `${bad} WRONG` : "all right");
process.exit(bad ? 1 : 0);
