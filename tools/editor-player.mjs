// The script editor as a player has it (round 17, 2026-12-25): no loose tables, input by the [Editor] setting and not by agent mode.
// Agent mode only sends the keys and clicks: [Debug] Agent is set to 0 in the ini once the exe answers (each host reads it for the
// editor's input later than for the agent), so an editor window that answers does so because of [Editor] Enabled or ScriptEditorKey.
//
// usage: node tools/editor-player.mjs --game DIR --exe NAME.exe --out DIR [--case CASES] [--sum]
//   --case: a list of
//     off      [Editor] Enabled=0: ScrollLock opens nothing
//     input    Enabled=1: ScrollLock opens the editor, its Navpoint button answers, ScrollLock closes it
//     oldkey   Enabled=0, [Debug] ScriptEditorKey=F12: the same with F12
//     save     (64-bit Rust game) from packed files: edit Masad (a new creature), Save, Save again: whole files. They stay for the next cases.
//              The tables' edits and the level loaded again: tools/repro/editor-clean.txt
//     locked   (after save) masad_script.tbl held open without sharing: Save changes nothing and says so (capture locked.png)
//     cutscene (Rust) a packed cutscene script loaded and saved under its name
//   --sum: Sum.exe or another 32-bit exe: the level is loaded from the menu (its newest save, a copy of the scenario's) and not by loadsave.
//   After "save" the settings window's "undo" (rs_editor_backup_undo) can be tried by hand or by its unit tests.
// The folder's name must say "editor". Deletes nothing: the caller looks after the files (each case prints what lies there).
import { readFileSync, writeFileSync, existsSync, copyFileSync, utimesSync, mkdirSync, readdirSync, statSync, renameSync } from "node:fs";
import { join, resolve, dirname, basename } from "node:path";
import { fileURLToPath } from "node:url";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(`--${n}`); return i >= 0 ? args[i + 1] : d; };
const game = resolve(opt("game", "")), exe = opt("exe"), out = resolve(opt("out", ".")), sum = args.includes("--sum");
const cases = opt("case", "off,input,oldkey").split(",");
if (!exe || !/editor/i.test(basename(game))) { console.error("usage: node tools/editor-player.mjs --game EDITORDIR --exe NAME.exe --out DIR [--case LIST] [--sum]"); process.exit(2); }
mkdirSync(out, { recursive: true });
const ini = join(game, "summonerfix.ini"), keep = ini + ".before-editor-player";
if (existsSync(keep)) { console.error(`${keep} exists: a run did not finish. Restore it by hand first.`); process.exit(1); }
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const env = { ...process.env, SUMMONER_GAME: game, SUMMONER_EXE: exe };
const agent = (...a) => new Promise((ok) => {
  const p = spawn(process.execPath, [join(repo, "tools", "agent.mjs"), ...a], { cwd: repo, env, stdio: ["ignore", "pipe", "pipe"] });
  let s = ""; p.stdout.on("data", (d) => (s += d)); p.stderr.on("data", (d) => (s += d)); p.on("close", (code) => ok({ code, s }));
});
let log = "", bad = 0;
const run = async (c) => { const r = await agent("run", c); log += `> ${c}\n${r.s}\n`; return r.s; };
const check = (name, ok, more = "") => { console.log(`${ok ? "ok  " : "FAIL"} ${name}${more ? `: ${more}` : ""}`); if (!ok) bad++; };
function setIni(section, key, value) {   // repro-run's
  const text = readFileSync(ini, "latin1"), m = new RegExp(`(^\\[${section}\\][^\\[]*)`, "m").exec(text);
  const line = new RegExp(`^${key}=.*$`, "m");
  writeFileSync(ini, !m ? text + `\r\n[${section}]\r\n${key}=${value}\r\n`
    : text.replace(m[1], () => line.test(m[1]) ? m[1].replace(line, `${key}=${value}`) : m[1].replace(/\s*$/, `\r\n${key}=${value}\r\n`)), "latin1");
}
const tables = () => Object.fromEntries(["", "data\\scripts", "data\\tables", "data\\tables\\levels", "data\\editor-backups\\working"].flatMap((d) => {
  const p = join(game, d); if (!existsSync(p)) return [];
  return readdirSync(p).filter((f) => /\.(tbl|bak|int)$/i.test(f)).map((f) => [join(d, f), `${statSync(join(p, f)).size} ${createHash("sha1").update(readFileSync(join(p, f))).digest("hex").slice(0, 10)}`]);
}));
const show = (t) => Object.entries(t).map(([k, v]) => `${k} (${v})`).join(", ") || "no loose tables";

const saveFile = join(repo, "testsaves", "playthrough", "pt-01-masad-after-barbarian.sav");
const flag = async () => { const m = /^5fbfd8: ([0-9A-F]{2})/im.exec(await run("peek 5fbfd8 4")); return m ? (parseInt(m[1], 16) & 0x80) !== 0 : null; };
async function load() {
  await run(sum ? "click 744 368; wait 2500; click 798 368; wait 1500" : "loadsave repro.sav; wait 1500");
  for (let i = 0; i < 120; i++) { if (/state=4\b/.test(await run("info"))) break; await sleep(250); }
  await run("wait 3000");
}
async function start(settings) {
  const dst = join(game, "savetest", "repro.sav"), date = new Date("2027-01-01T00:00:00Z");
  mkdirSync(dirname(dst), { recursive: true }); copyFileSync(saveFile, dst); utimesSync(dst, date, date);
  for (const [s, k, v] of [["Debug", "Agent", "1"], ["Editor", "Enabled", "0"], ["Editor", "Key", "ScrollLock"], ["Debug", "ScriptEditorKey", "none"], ...settings]) setIni(s, k, v);
  log += (await agent("start", "--wait", "90")).s;
  setIni("Debug", "Agent", "0");
  await sleep(1500);   // the ini watcher
  await load();
}
const stop = async () => { log += (await agent("stop")).s; };
const shot = async (n) => { await run(`capture ${n}`); const p = join(game, "agent", `${n}.png`); if (existsSync(p)) copyFileSync(p, join(out, `${n}.png`)); };
// The editor's Add button's list opens over the world when it answers: compared by the picture's file (the editor's own window area only).
const area = (n) => { const b = readFileSync(join(game, "agent", `${n}.bmp`)), off = b.readUInt32LE(10), w = b.readInt32LE(18), h = b.readInt32LE(22), stride = (w * 3 + 3) & ~3, H = createHash("sha1");
  for (let y = 300; y < 380; y++) H.update(b.subarray(off + (h - 1 - y) * stride + 645 * 3, off + (h - 1 - y) * stride + 760 * 3)); return H.digest("hex"); };

copyFileSync(ini, keep);
try {
  for (const c of cases) {
    log += `==== ${c}\n`;
    if (c === "off" || c === "input" || c === "oldkey") {
      const key = c === "oldkey" ? "F12" : "ScrollLock";
      await start(c === "off" ? [] : c === "input" ? [["Editor", "Enabled", "1"]] : [["Debug", "ScriptEditorKey", "F12"]]);
      check(`${c}: closed after loading`, (await flag()) === false);
      await run(`postkey ${key}; wait 700`);
      const open = await flag();
      check(`${c}: ${key} ${c === "off" ? "opens nothing" : "opens the editor"}`, open === (c !== "off"));
      await shot(`${c}-1`);
      await run("click 690 403; wait 700"); await shot(`${c}-2`);
      if (c !== "off") {
        check(`${c}: the object list answers the mouse`, area(`${c}-1`) !== area(`${c}-2`));
        await run(`click 690 403; wait 300; postkey ${key}; wait 700`);
        check(`${c}: ${key} closes it`, (await flag()) === false);
      }
      await stop();
    } else if (c === "save") {
      const t0 = tables();
      check("save: nothing loose before", !Object.keys(t0).some((k) => /masad|level_items/i.test(k)), show(t0));
      await start([["Editor", "Enabled", "1"]]);
      // the edits of editor-masad.txt, by its own lines, up to the Save dialog
      const lines = readFileSync(join(repo, "tools", "repro", "editor-masad.txt"), "utf8").split(/\r?\n/).map((l) => l.replace(/(^|\s)#.*/, "").trim()).filter(Boolean);
      const edits = lines.slice(lines.indexOf("click 690 403"), lines.indexOf("click 186 421"));
      await run("postkey ScrollLock; wait 1000");
      for (let i = 0; i < edits.length; i += 40) await run(edits.slice(i, i + 40).join("; "));
      await shot("save-edited");
      await run("click 186 421; wait 800"); await shot("save-dialog");
      await run("click 546 217; wait 2500"); await shot("save-1");
      const t1 = tables(); check("save: the script was written", !!t1["masad_script.tbl"], show(t1));
      await run("click 186 421; wait 800; click 546 217; wait 2500"); await shot("save-2");
      const t2 = tables();
      check("save: the second Save gives the same whole script, and the first as .bak", t2["masad_script.tbl"] === t1["masad_script.tbl"] && t2["masad_script.tbl.bak"] === t1["masad_script.tbl"], show(t2));
      await run("postkey ScrollLock; wait 500");
      check("save: closed", (await flag()) === false);
      await stop();
    } else if (c === "locked") {
      await start([["Editor", "Enabled", "1"]]);
      const t0 = tables();
      const holder = spawn("powershell", ["-NoProfile", "-Command", "$f=[IO.File]::Open($env:HOLD,'Open','Read','Read'); 'held'; [Console]::In.ReadLine() | Out-Null; $f.Close()"], { env: { ...process.env, HOLD: join(game, "masad_script.tbl") }, stdio: ["pipe", "pipe", "inherit"] });
      await new Promise((r) => holder.stdout.once("data", r));
      await run("postkey ScrollLock; wait 1000; click 186 421; wait 800; click 546 217; wait 2500"); await shot("locked");
      const t1 = tables(); check("locked: nothing changed", JSON.stringify(t0) === JSON.stringify(t1), show(t1));
      holder.stdin.end("\n"); await new Promise((r) => holder.once("close", r));
      await stop();
    } else if (c === "cutscene") {
      await start([["Editor", "Enabled", "1"]]);
      await run("postkey ScrollLock; wait 1000; click 236 422; wait 700"); await shot("cut-levels");
      await run("click 465 213; wait 700"); await shot("cut-list");
      await run("click 338 146; wait 450; click 546 242; wait 1500"); await shot("cut-loaded");
      await run("click 186 421; wait 800; click 507 189; wait 700"); await shot("cut-dialog");
      await run("click 546 217; wait 2500"); await shot("cut-saved");
      const t = tables(); check("cutscene: a _cscript.tbl was written", Object.keys(t).some((k) => /_cscript\.tbl$/i.test(k)), show(t));
      await stop();
    } else console.log(`unknown case ${c}`);
  }
} finally {
  await agent("stop");
  renameSync(keep, ini);
  writeFileSync(join(out, "player.log"), log);
}
process.exit(bad ? 1 : 0);
