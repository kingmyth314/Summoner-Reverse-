// Run one script editor scenario (tools/repro/editor-*.txt) in the editor's own test folder, on the 64-bit build (through
// tools/repro-run.mjs) or on Sum-orig.exe (--orig: the same commands by wall clock, with the input patch of
// src/rust/notes/editor-trial.md section 1), and collect every file the editor wrote. Round 13, 2026-12-21.
//
// usage: node tools/editor-run.mjs --script tools/repro/editor-X.txt --exe NAME.exe --out DIR [--orig] [--game DIR] [--limit SEC] [--grow MB]
//        [--extra "REPRO-RUN OPTIONS"]
// The scenario's header says what the folder needs:
//   #save testsaves/...sav            the save it starts from
//   #loose NAME.tbl ...               retail tables extracted loose before the run (Save refuses files still in a .vpp)
//   #level NAME                       C221: NAME.tbl must have "#Ambient Sounds", level_items.tbl "#Level: "NAME"" or "#End"
//   #ini SECTION KEY=VALUE            an ini key for the run, in both exes (repro-run's lines; --orig sets them itself and puts the ini back)
// A mouse command may end in "# @at X Y Z", the world position it points at. --orig works the pixel out from the camera at that
// moment (its camera is never quite the same); "# @at X Y Z @rel DX DY" on a drag makes its end DX DY pixels from its start; --fill (64-bit build) runs the scenario with the camera read before each such
// command and writes the pixels into the scenario file (run it twice: a corrected click can move a later camera). The agent's
// answer holds 16 KB, so the fill run leaves out the lines marked "#t" (typed text) and the captures.
// The folder: the first run writes editor-run-baseline.json (the files of the clean folder); every later run first deletes, one
// by one, the files of the four folders that are not in it (a run stopped from outside leaves the editor's files behind).
//   #strip NAME.tbl LINE              (C221 only) the lines that are exactly LINE are taken out of the loose NAME.tbl once the run
//                                     has written the capture named by "#strip-after CAPTURE" (the level has loaded by then: the
//                                     level load itself parses the table and stops with a modal error box without the line, 2026-12-21)
//   #noc221                           only the C221 scenario: skip that check (the watcher's limit is its safety)
// Safety: refuses the shared test folders and any folder whose name does not say "editor"; kills its own exe at the time limit or
// when the table folders and the game folder's own files grow by more than --grow MB (50); deletes only the tables it put there
// itself and the files that were not there before the run (each by its full path, listed in DIR/files.txt); never a folder.
import { readFileSync, writeFileSync, existsSync, copyFileSync, unlinkSync, mkdirSync, readdirSync, statSync, utimesSync } from "node:fs";
import { join, resolve, dirname, basename } from "node:path";
import { fileURLToPath } from "node:url";
import { spawn, execFileSync } from "node:child_process";
import { readDirectory } from "./vpp.mjs";
import { openSync, readSync, closeSync } from "node:fs";
import { deflateSync, crc32 } from "node:zlib";
import { createHash } from "node:crypto";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(`--${n}`); return i >= 0 ? args[i + 1] : d; };
const orig = args.includes("--orig");
const game = resolve(opt("game", join(process.env.USERPROFILE || ".", "SummonerToolchain", "editor-test")));
const exe = opt("exe"), scriptFile = opt("script"), outArg = opt("out");
if (!exe || !scriptFile || !outArg) { console.error("usage: node tools/editor-run.mjs --script S --exe NAME --out DIR [--orig]"); process.exit(2); }
if (!/editor/i.test(basename(game)) || /rebuilt-test|savegame/i.test(game)) { console.error(`${game}: not an editor test folder`); process.exit(2); }
if (!/editor/i.test(exe)) { console.error("the exe's name must say editor (agent.mjs stops games by exe name)"); process.exit(2); }
const out = resolve(outArg);
mkdirSync(out, { recursive: true });
const limitMs = Number(opt("limit", "300")) * 1000, growMax = Number(opt("grow", "50")) * 1048576;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const raw = readFileSync(scriptFile, "utf8").split(/\r?\n/);
const head = (k) => raw.map((l) => new RegExp(`^#${k}\\s*(.*)$`).exec(l)).filter(Boolean).map((m) => m[1].trim());
const save = head("save")[0], loose = head("loose").join(" ").split(/\s+/).filter(Boolean), level = head("level")[0];
const iniLines = raw.map((l) => /^#ini\s+(\w+)\s+([^=\s]+)=(.*)$/.exec(l.trim())).filter(Boolean).map((m) => [m[1], m[2], m[3].trim()]);
const iniFile = join(game, "summonerfix.ini"), iniBackup = iniFile + ".before-editor-run";
function setIni(text, section, key, value) {   // tools/repro-run.mjs's
  const sec = new RegExp(`(^\\[${section}\\][^\\[]*)`, "m");
  const m = sec.exec(text);
  if (!m) return text + `\r\n[${section}]\r\n${key}=${value}\r\n`;
  const body = m[1], line = new RegExp(`^${key}=.*$`, "m");
  const nb = line.test(body) ? body.replace(line, `${key}=${value}`) : body.replace(/\s*$/, `\r\n${key}=${value}\r\n`);
  return text.replace(body, nb);
}
if (!save) { console.error("the scenario has no #save line"); process.exit(2); }

// The folders the editor writes in or deletes from: the game folder itself and the table folders. Only plain files are looked at.
const dirs = [game, join(game, "data", "scripts"), join(game, "data", "tables"), join(game, "data", "tables", "levels")];
for (const d of dirs) mkdirSync(d, { recursive: true });
const list = () => new Map(dirs.flatMap((d) => readdirSync(d, { withFileTypes: true }).filter((e) => e.isFile()).map((e) => {
  const p = join(d, e.name); let s; try { s = statSync(p); } catch { return null; }
  // the tables by their bytes: the 64-bit build's repeatable runs give every file it writes the same date
  // a Save renames its N.int while the watcher looks: gone between the list and the read is no error (2026-12-25)
  try { return [p, `${s.size} ${/\.(tbl|bak|int)$/i.test(p) ? createHash("sha1").update(readFileSync(p)).digest("hex") : s.mtimeMs}`]; } catch { return null; }
}).filter(Boolean)));
const size = () => { let n = 0; for (const v of list().values()) n += Number(v.split(" ")[0]); return n; };

function extract(name) {   // one table of tables.vpp, found by its exact name in any case
  const vpp = join(game, "tables.vpp"), f = readDirectory(vpp).files.find((x) => x.name.toLowerCase() === name.toLowerCase());
  if (!f) throw new Error(`${name} is not in tables.vpp`);
  const fd = openSync(vpp, "r"), b = Buffer.alloc(f.size);
  readSync(fd, b, 0, f.size, f.offset); closeSync(fd);
  return { name: f.name, data: b };
}
const placeOf = (n) => /script\.tbl$/i.test(n) ? dirs[1] : /^level_items\.tbl$/i.test(n) ? dirs[2] : dirs[3];

const state = join(game, "editor-run-baseline.json");
if (!existsSync(state)) writeFileSync(state, JSON.stringify([...list().keys()]));
const baseline = new Set(JSON.parse(readFileSync(state, "utf8")));
for (const p of list().keys()) if (p !== state && !baseline.has(p) && dirs.includes(dirname(p)) && /\.(tbl|bak|int)$/i.test(p)) { console.log(`left by an earlier run, deleted: ${p}`); unlinkSync(p); }
const before = list();
const placed = [];
for (const n of loose) {
  const t = extract(n), p = join(placeOf(n), t.name);
  if (before.has(p)) { console.error(`${p} is already there: not mine, not overwritten`); process.exit(1); }
  writeFileSync(p, t.data); placed.push(p);
}
if (level && !head("noc221").length) {
  const text = (n) => { const p = placed.find((q) => basename(q).toLowerCase() === n.toLowerCase()); return p ? readFileSync(p, "latin1").split("\r\n") : null; };
  const lt = text(`${level}.tbl`), li = text("level_items.tbl");
  if (lt && !lt.includes("#Ambient Sounds")) { console.error("C221: the level table has no #Ambient Sounds line"); process.exit(1); }
  if (li && !li.some((l) => l === `#Level: "${level}"` || l.startsWith("#End"))) { console.error("C221: level_items.tbl has neither line"); process.exit(1); }
}

// The watcher: ends this run's exe, and only it, by name (the names are this folder's own).
const start = size(), t0 = Date.now();
let killed = "", done = false, peak = 0;
const kill = () => { try { execFileSync("taskkill", ["/IM", exe, "/F"], { stdio: "ignore" }); } catch {} };
const stripAfter = head("strip-after")[0];
let stripped = !stripAfter;
const strip = () => {
  for (const st of head("strip")) {
    const m = /^(\S+)\s+(.*)$/.exec(st), p = m && placed.find((q) => basename(q).toLowerCase() === m[1].toLowerCase());
    if (p) writeFileSync(p, Buffer.from(readFileSync(p, "latin1").split("\r\n").filter((l) => l !== m[2]).join("\r\n"), "latin1"));
  }
};
const watch = (async () => {
  while (!done) {
    if (!stripped) { const c = join(game, "agent", `${stripAfter}.bmp`); if (existsSync(c) && statSync(c).mtimeMs >= t0) { strip(); stripped = true; console.log("stripped"); } }
    const g = size() - start; peak = Math.max(peak, g);
    if (g > growMax) { killed = `grew by ${(g / 1048576).toFixed(1)} MB`; kill(); return; }
    if (Date.now() - t0 > limitMs) { killed = `time limit ${limitMs / 1000} s`; kill(); return; }
    await sleep(200);
  }
})();
const env = { ...process.env, SUMMONER_GAME: game, SUMMONER_EXE: exe };
const node = (...a) => new Promise((ok) => {
  const p = spawn(process.execPath, a, { cwd: repo, env, stdio: ["ignore", "pipe", "pipe"] });
  let s = ""; p.stdout.on("data", (d) => (s += d)); p.stderr.on("data", (d) => (s += d)); p.on("close", (code) => ok({ code, s }));
});
const agent = (...a) => node(join(repo, "tools", "agent.mjs"), ...a);

// 24-bit bottom-up BMP -> PNG (agent.mjs has the same function, but importing it would run its command line).
function png(path) {
  const b = readFileSync(path), off = b.readUInt32LE(10), w = b.readInt32LE(18), h = b.readInt32LE(22), stride = (w * 3 + 3) & ~3;
  const rows = Buffer.alloc((w * 3 + 1) * h);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) for (let c = 0; c < 3; c++) rows[y * (w * 3 + 1) + 1 + x * 3 + c] = b[off + (h - 1 - y) * stride + x * 3 + 2 - c];
  const chunk = (type, data) => {
    const len = Buffer.alloc(4), crc = Buffer.alloc(4), td = Buffer.concat([Buffer.from(type, "latin1"), data]);
    len.writeUInt32BE(data.length); crc.writeUInt32BE(crc32(td) >>> 0); return Buffer.concat([len, td, crc]);
  };
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr[8] = 8; ihdr[9] = 2;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", ihdr), chunk("IDAT", deflateSync(rows)), chunk("IEND", Buffer.alloc(0))]);
}

// World position -> capture pixel: the eye (gr_eye_matrix, gr_eye_pos) and a linear fit of the editor's mouse ray
// (script_editor_mouse_ray) at five capture points, the same in Sum.exe and the 64-bit build (Observed, 2026-12-21, 1280x720
// capture of a 2560x1440 screen, [Display] GameWidth=1024): x/z = (cx - 640) * 0.001582, y/z = (311.24 - cy) * 0.0015811.
const CAMERA = ["peek 26927c0 36", "peek 2682a80 12"];
function pixels(answer) {   // every camera block of an agent answer -> a function from a world position to a pixel
  const get = (a) => [...answer.matchAll(new RegExp(`^${a}:((?: [0-9A-F]{2})+)`, "gmi"))].map((m) => {
    const b = Buffer.from(m[1].trim().split(" ").map((x) => parseInt(x, 16))); return Array.from({ length: b.length >> 2 }, (_, i) => b.readFloatLE(i * 4)); });
  const [m, e] = ["26927C0", "2682A80"].map(get);
  return m.map((r, i) => (p) => {
    const d = p.map((v, j) => v - e[i][j]), dot = (o) => d[0] * r[o] + d[1] * r[o + 1] + d[2] * r[o + 2], z = dot(6);
    return { x: Math.round(640 + dot(0) / z / 0.001582), y: Math.round(311.24 - dot(3) / z / 0.0015811), behind: z <= 0 };
  });
}
const AT = /^(\w+(?:\s+(?:left|right))?)\s+-?\d+\s+-?\d+(.*?)\s*#\s*@at\s+(\S+)\s+(\S+)\s+(\S+)(?:\s+@rel\s+(-?\d+)\s+(-?\d+))?/;
const rest = (m, p) => (m[6] !== undefined ? ` ${p.x + Number(m[6])} ${p.y + Number(m[7])}` : m[2]);   // a drag's end

const PATCH = "c3 F605D8BF5F0080740B6A0150E8DABE0F0083C40850E841D5FDFF83C40485C075DAC3";
let code = 0, log = "";
if (!orig) {
  const fill = args.includes("--fill"), used = fill ? join(out, "fill.txt") : scriptFile;
  if (fill) writeFileSync(used, raw.filter((l) => !/#t\s*$/.test(l) && !/^capture\s/.test(l)).flatMap((l) => (AT.test(l) ? [...CAMERA, l] : [l])).join("\n"));
  const r = await node(join(repo, "tools", "repro-run.mjs"), "--save", save, "--script", used, "--out", join(out, "trace.txt"),
    "--game", game, "--exe", exe, "--log", join(out, "agent.log"), ...(opt("extra") ? opt("extra").split(" ") : []));
  code = r.code; log = r.s;
  if (fill && code === 0) {
    const px = pixels(readFileSync(join(out, "agent.log"), "utf8")); let i = 0;
    if (px.length !== raw.filter((l) => AT.test(l)).length) { log += `fill: ${px.length} camera reads for ${raw.filter((l) => AT.test(l)).length} positions (the answer was cut?): nothing written state=\n`; px.length = 0; }
    if (px.length)
    writeFileSync(scriptFile, raw.map((l) => {
      const m = AT.exec(l); if (!m) return l;
      const p = px[i++]([m[3], m[4], m[5]].map(Number)), t = `${m[1]} ${p.x} ${p.y}${rest(m, p)}   # @at ${m[3]} ${m[4]} ${m[5]}${m[6] !== undefined ? ` @rel ${m[6]} ${m[7]}` : ""}`;
      log += `fill: ${l}  ->  ${p.x} ${p.y}${p.behind || p.x < 0 || p.x > 1279 || p.y < 0 || p.y > 582 ? "  OFF SCREEN" : ""} state=\n`;
      return t;
    }).join("\n"));
  }
} else {
  const dst = join(game, "savetest", "repro.sav"), date = new Date("2027-01-01T00:00:00Z");
  copyFileSync(save, dst); utimesSync(dst, date, date);
  // "#ini SECTION KEY=VALUE" lines (2026-12-21, stage 2: [ConsoleKeys] bindings) are set for Sum.exe too, as repro-run does for
  // the 64-bit build: summonerfix.ini is copied first and put back after the run (setIni below is repro-run's).
  if (iniLines.length) {
    if (existsSync(iniBackup)) { console.error(`${iniBackup} exists: a previous run did not finish. Restore it by hand first.`); process.exit(1); }
    copyFileSync(iniFile, iniBackup);
    let text = readFileSync(iniFile, "latin1");
    for (const [sec, k, v] of iniLines) text = setIni(text, sec, k, v);
    writeFileSync(iniFile, text, "latin1");
  }
  log += (await agent("start", "--wait", "90")).s;
  log += (await agent("run", "click 744 368; wait 2500; click 798 368; wait 1500")).s;
  // the menu's Load, the newest save (repro.sav): the game is in state 4 once the level is loaded
  for (let i = 0; i < 60; i++) { const r = await agent("run", "info"); if (/state=4\b/.test(r.s)) { log += r.s; break; } await sleep(250); }
  const cmds = [];
  let first = true;
  for (const l0 of raw) {
    const at = AT.exec(l0);
    if (at) { cmds.push([null, 60, at]); continue; }
    const l = l0.replace(/(^|\s)#.*/, "").trim(); if (!l) continue;
    const w = l.split(/\s+/);
    if (w[0] === "atframe") { cmds.push([`wait ${first ? 1000 : 300}`, 1000]); first = false; continue; }
    if (w[0] === "waitframes") { const ms = Math.ceil(Number(w[1]) * 1000 / 60); cmds.push([`wait ${ms}`, ms]); continue; }
    cmds.push([l, w[0] === "wait" ? Number(w[1]) : /^(click|key|drag|postkey)$/.test(w[0]) ? 700 : 60]);
    if (/^poke 5fbfd8 81$/i.test(l)) {
      const [ret, hex] = PATCH.split(" ");
      cmds.push(["wait 500", 500], [`pokecode 434440 ${ret}`, 60], ["wait 300", 300]);
      hex.match(/../g).forEach((b, i) => cmds.push([`pokecode ${(0x434445 + i).toString(16)} ${b}`, 60]));
      cmds.push(["wait 100", 100], ["pokecode 434440 e8", 60]);
    }
  }
  let all = "";
  for (let i = 0; i < cmds.length && !killed;) {
    const part = []; let ms = 0;
    if (cmds[i][2]) {
      const m = cmds[i++][2], r = await agent("run", CAMERA.join("; ")), p = pixels(r.s)[0]([m[3], m[4], m[5]].map(Number));
      log += `at ${m[3]} ${m[4]} ${m[5]}: ${p.x} ${p.y}${p.behind ? " BEHIND" : ""} state=\n`;
      part.push(`${m[1]} ${p.x} ${p.y}${rest(m, p)}`);
    }
    while (i < cmds.length && !cmds[i][2] && ms < 40000 && part.length < 150) { part.push(cmds[i][0]); ms += cmds[i][1]; i++; }
    const r = await agent("run", part.join("; ")); all += r.s;
    if (r.code !== 0) { code = 1; break; }
  }
  writeFileSync(join(out, "agent.log"), all);
  if (!killed) log += (await agent("stop")).s;
  if (iniLines.length) { if (killed) await sleep(1500); copyFileSync(iniBackup, iniFile); unlinkSync(iniBackup); }
}
done = true; await watch;
if (killed) { code = 3; await sleep(1500); }
// Collect: every new or changed file; then the folder is as before the run.
const after = list(), rows = [];
for (const [p, v] of after) {
  if (p === state || before.get(p) === v || /^summonerfix\.(ini|log)/i.test(basename(p)) || /\.profraw$/i.test(p) || basename(p) === "errorlog.txt") continue;
  if (before.has(p)) { rows.push(`changed ${p.slice(game.length + 1)}`); continue; }
  const rel = p.slice(game.length + 1), name = rel.replace(/\\/g, "__");
  if (!killed) copyFileSync(p, join(out, name));
  rows.push(`${placed.includes(p) ? "loose" : "new"} ${rel} ${statSync(p).size}`);
  unlinkSync(p);
}
for (const p of placed) if (!after.has(p)) rows.push(`gone ${p.slice(game.length + 1)}`);
// the captures of this run (the agent's answer is cut at 16 KB, so by date): PNG copies in the output folder
for (const f of readdirSync(join(game, "agent"))) if (/\.bmp$/i.test(f) && statSync(join(game, "agent", f)).mtimeMs >= t0 - 1000)
  writeFileSync(join(out, f.replace(/\.bmp$/i, ".png")), png(join(game, "agent", f)));
if (existsSync(join(out, "agent.log")) && statSync(join(out, "agent.log")).size >= 16380) console.log("note: the agent's answer reached 16 KB and was cut (later lines, LATE included, are missing)");
writeFileSync(join(out, "files.txt"), rows.join("\n") + "\n");
writeFileSync(join(out, "run.log"), log);
console.log(log.split("\n").filter((l) => /state=|problems|LATE|unknown|crash|not running|ready|scenario:|repro-run:/.test(l)).join("\n"));
console.log(rows.join("\n"));
console.log(`${orig ? "original" : exe}: exit ${code}${killed ? `, KILLED: ${killed}` : ""}; ${((Date.now() - t0) / 1000).toFixed(0)} s; growth peak ${(peak / 1024).toFixed(0)} KB`);
process.exit(code);
