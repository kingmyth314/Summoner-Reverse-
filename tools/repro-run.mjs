// Run one repeatable scenario (docs/future/repeatable-runs.md, 2026-12-12) and keep its state trace.
// Build-agnostic: any exe with the repeatable-run keys (the 64-bit experimental build since 2026-12-12) in any test
// folder. It backs up summonerfix.ini, sets the keys in the first [Debug] section, starts the exe in agent mode, loads
// the save with the agent's loadsave (the epoch: frame 0), runs the scenario's frame-numbered commands on the game
// thread, stops the game at the last frame, restores the ini and copies the trace.
//
// usage:
//   node tools/repro-run.mjs --save testsaves/04-undead-rider.sav --script tools/repro/undead-rider.txt \
//        --out C:/somewhere/a.txt [--frames 3700] [--seed 12345] [--dt 1/60] [--every 60] [--dump-from A --dump-to B]
//        [--pace] [--rand] [--before CMDS] [--game DIR] [--exe NAME] [--log FILE] [--filetrace]
// --filetrace: also the file trace ([Debug] FileTrace, src/decomp/modern/file_trace.cpp: the saves written and the tables
// parsed), copied to TRACE.files.txt; compare two with tools/file-trace-diff.mjs.
// --pixtrace N, --gltrace, --grtrace: also the picture hash every N frames ([Debug] PixTrace, modern/pix_trace.cpp), the
// OpenGL call hash (GlTrace) and the renderer call hash (GrTrace), copied to TRACE.pix.txt, .gl.txt and .gr.txt; compare with
// tools/pix-trace-diff.mjs, gl-trace-diff.mjs, gr-trace-diff.mjs. A scenario's own #ini lines for these keys are overridden.
// --tableimage [--tableimage-dump NAMES|all] [--tableimage-every N], --globalsimage: the table image ([Debug] TableImage,
// modern/table_image.cpp) and the globals image (GlobalsImage, modern/globals_image.cpp), copied to TRACE.tables.txt and
// TRACE.globals.bin; compare with tools/table-image-diff.mjs and tools/globals-image-diff.mjs (round 12, 2026-12-20; the
// image's second form, round 13). --startuplists: the start-up lists at WinMain ([Debug] StartupLists, modern/startup_lists.cpp),
// copied to TRACE.startup.txt; compare with tools/startup-lists-diff.mjs (round 13, 2026-12-21).
// --vkvalidate: the run under the Vulkan renderer with the Khronos validation layer ([Display] Renderer=Vulkan, [Debug] VulkanValidation=1;
// round 14, 2026-12-22). The screen mode is left as the folder has it, except that Mode=Exclusive becomes Window (never a display-mode
// change). Afterwards summonerfix.log (the host deletes it at each start, so it is this run's) is read: its validation errors and warnings are counted into the summary
// ("vkvalidate: ..." line) and written to TRACE.vkval.txt (the counts, per message id, then the messages without their times). The exe
// logs only its first 200 messages; a count of 200 means "at least". A run whose log never says "validation layer on" fails.
// --vkcount LOG --out TRACE: no run, the same count from a summonerfix.log kept from an earlier run.
// --pixref TRACE.pix.txt: with --pixtrace, the pictures that differ from that run's are saved too, as TRACE.odd-EPOCH-FRAME.bmp;
// --pixsave FRAME: that frame's picture is.
// --log FILE: the agent's whole answer to the script (every command's output: party, flag, npcdead ... lines).
// --before "CMDS": commands run before the load (e.g. "wait 30000" in the menu; the epoch makes them not matter).
// --rand: also the callers of every rand call ("R" lines; StateTraceRand). --game / --exe default to SUMMONER_GAME / SUMMONER_EXE (as tools/agent.mjs). The script holds agent commands, one
// per line, with "atframe N" / "waitframes N" between them (frames since the load); # starts a comment (at the start of a line or after white space). Commands with
// a duration (click, key, postkey, drag, wait) are turned into frame steps by the game (modern/agent.cpp). A line
// "#ini SECTION KEY=VALUE" sets that ini key for the run (restored afterwards), e.g. "#ini ConsoleKeys Numpad1=slew".
// --frames: the frame to stop at (default: the script's last atframe). Compare two traces with tools/trace-diff.mjs.
import { readFileSync, writeFileSync, existsSync, renameSync, unlinkSync, copyFileSync, mkdirSync, utimesSync, readdirSync } from "node:fs";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (name, def) => { const i = args.indexOf(`--${name}`); return i >= 0 ? args[i + 1] : def; };
const flag = (name) => args.includes(`--${name}`);
const game = resolve(opt("game", process.env.SUMMONER_GAME || join(repo, "Summoner")));
const exe = opt("exe", process.env.SUMMONER_EXE || "Sum.exe");
const save = opt("save"), scriptFile = opt("script"), out = opt("out");
// --vkcount LOG --out TRACE: no run; counts the validation messages of a summonerfix.log kept from an earlier run (as --vkvalidate does).
if (opt("vkcount") && out) process.exit(vkSummary(resolve(opt("vkcount"))) ? 0 : 1);
if (!save || !scriptFile || !out) {
  console.error("usage: node tools/repro-run.mjs --save SAVE --script SCRIPT --out TRACE [--frames N] [--seed N] [--dt 1/60] [--every N] [--dump-from A --dump-to B] [--pace] [--game DIR] [--exe NAME]");
  process.exit(2);
}
const ini = join(game, "summonerfix.ini"), backup = ini + ".before-repro";
const agentDir = join(game, "agent");
const traceName = "agent\\repro-statetrace.txt";
const fileTraceName = "agent\\repro-filetrace.txt";
// The optional traces: [option, ini key, its value, file in agent\\, suffix of the copy].
const extra = [["pixtrace", "PixTrace", opt("pixtrace"), "repro-pixtrace.txt", ".pix.txt"], ["gltrace", "GlTrace", "1", "repro-gltrace.txt", ".gl.txt"],
  ["grtrace", "GrTrace", "1", "repro-grtrace.txt", ".gr.txt"], ["tableimage", "TableImage", "1", "repro-tableimage.txt", ".tables.txt"],
  ["globalsimage", "GlobalsImage", "1", "repro-globalsimage.bin", ".globals.bin"], ["startuplists", "StartupLists", "1", "repro-startuplists.txt", ".startup.txt"]].filter(([o]) => flag(o));
if (flag("pixtrace") && !(Number(opt("pixtrace")) > 0)) { console.error("--pixtrace needs a number of frames"); process.exit(2); }
const vkValidate = flag("vkvalidate");
const hostLog = join(game, "summonerfix.log");   // modern/host.cpp's log: deleted at each start, so the whole file is this run's
const oddPictures = () => readdirSync(agentDir).filter((f) => /^pixodd-\d+-\d+\.bmp$/.test(f));     // modern/pix_trace.cpp's
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// The keys go into the first section of that name (a second [Debug] is ignored by the game).
function setIni(text, section, key, value) {
  const sec = new RegExp(`(^\\[${section}\\][^\\[]*)`, "m");
  const m = sec.exec(text);
  if (!m) return text + `\r\n[${section}]\r\n${key}=${value}\r\n`;
  const body = m[1], line = new RegExp(`^${key}=.*$`, "m");
  const nb = line.test(body) ? body.replace(line, `${key}=${value}`) : body.replace(/\s*$/, `\r\n${key}=${value}\r\n`);
  return text.replace(body, nb);
}

function agent(...a) {
  return execFileSync(process.execPath, [join(repo, "tools", "agent.mjs"), ...a], {
    encoding: "utf8", env: { ...process.env, SUMMONER_GAME: game, SUMMONER_EXE: exe }, timeout: 300000 });
}

function running() {
  try {
    return execFileSync("tasklist", ["/FI", `IMAGENAME eq ${exe}`, "/NH"], { encoding: "utf8" }).toLowerCase().includes(exe.toLowerCase().slice(0, 25));
  } catch { return false; }
}

// The agent protocol of tools/agent.mjs, with a timeout as long as the scenario needs.
async function run(commands, timeoutMs) {
  const res = join(agentDir, "result.txt");
  if (existsSync(res)) unlinkSync(res);
  writeFileSync(join(agentDir, "cmd.tmp"), commands.replace(/;/g, "\n"));
  renameSync(join(agentDir, "cmd.tmp"), join(agentDir, "cmd.txt"));
  const t0 = Date.now();
  while (!existsSync(res)) {
    if (Date.now() - t0 > timeoutMs) throw new Error("timed out waiting for the agent");
    if (!running()) throw new Error(`${exe} is not running (crashed?)`);
    await sleep(100);
  }
  await sleep(50);
  const text = readFileSync(res, "utf8");
  unlinkSync(res);
  return text;
}

const rawLines = readFileSync(scriptFile, "utf8").split(/\r?\n/);
// "#ini SECTION KEY=VALUE" lines (2026-12-13): ini keys the scenario needs, set for the run like the repro keys (for
// example [ConsoleKeys] bindings for developer commands sent with postkey).
const iniLines = rawLines.map((l) => /^#ini\s+(\w+)\s+([^=\s]+)=(.*)$/.exec(l.trim())).filter(Boolean).map((m) => [m[1], m[2], m[3].trim()]);
// A comment starts with # at the start of a line or after white space, so names such as "Iron Golem#1" keep theirs.
const lines = rawLines.map((l) => l.replace(/(^|\s)#.*/, "").trim()).filter(Boolean);
const lastAt = Math.max(0, ...lines.map((l) => /^atframe\s+(\d+)/i.exec(l)).filter(Boolean).map((m) => Number(m[1])));
const frames = Number(opt("frames", lastAt));
const dt = opt("dt", "1/60");
const [num, den] = dt.includes("/") ? dt.split("/").map(Number) : [Number(dt) / 1000, 1];
const wallLimit = Math.max(300000, (frames * num / den) * 1000 * 6 + 120000);   // generous: the run may be slower than real time

if (existsSync(backup)) {
  console.error(`${backup} exists: a previous run did not finish. Restore it by hand (copy it over summonerfix.ini) first.`);
  process.exit(1);
}
if (running()) agent("stop");
copyFileSync(ini, backup);
let code = 0;
try {
  let text = readFileSync(ini, "latin1");
  const keys = [["Agent", "1"], ["TestSaves", "1"], ["FixedSeed", opt("seed", "12345")], ["FixedFrameTime", dt],
    ["FixedFramePace", flag("pace") ? "1" : "0"], ["StateTrace", "1"], ["StateTraceEvery", opt("every", "60")],
    ["StateTraceDumpFrom", opt("dump-from", "-1")], ["StateTraceDumpTo", opt("dump-to", "-1")], ["StateTraceFile", traceName], ["StateTraceLast", String(frames)],
    ["StateTraceRand", flag("rand") ? "1" : "0"], ["FileTrace", flag("filetrace") ? "1" : "0"], ["FileTraceFile", fileTraceName]];
  for (const [k, v] of keys) text = setIni(text, "Debug", k, v);
  for (const [sec, k, v] of iniLines) text = setIni(text, sec, k, v);
  for (const [, key, value, file] of extra) {
    text = setIni(text, "Debug", key, value);
    text = setIni(text, "Debug", key + "File", "agent\\" + file);
    text = setIni(text, "Debug", key + "Last", String(frames));
    if (existsSync(join(agentDir, file))) unlinkSync(join(agentDir, file));
  }
  if (flag("tableimage")) { text = setIni(text, "Debug", "TableImageDump", opt("tableimage-dump", "")); text = setIni(text, "Debug", "TableImageEvery", opt("tableimage-every", "0")); }
  if (flag("pixref")) text = setIni(text, "Debug", "PixTraceRef", resolve(opt("pixref")));
  if (flag("pixsave")) text = setIni(text, "Debug", "PixTraceSave", opt("pixsave"));
  for (const f of oddPictures()) unlinkSync(join(agentDir, f));
  if (vkValidate) {
    text = setIni(text, "Display", "Renderer", "Vulkan");
    text = setIni(text, "Debug", "VulkanValidation", "1");
    const mode = /^\[Display\][^[]*?^Mode=(.*)$/m.exec(text);
    if (mode && /^\s*exclusive\s*$/i.test(mode[1])) text = setIni(text, "Display", "Mode", "Window");
  }
  // frame mode routes key presses to the frame loop; a scenario's own "#ini Game SkipIntroMovies=0" keeps the intro movies
  // (round 15, bink lane, 2026-12-23: the intro's MovieTrace; round 14's movies acceptance used a patched copy for this)
  if (!iniLines.some(([sec, k, v]) => sec.toLowerCase() === "game" && k.toLowerCase() === "skipintromovies" && v === "0")) text = setIni(text, "Game", "SkipIntroMovies", "1");
  // Autosave off, unless the scenario names [Experimental] Autosave itself (round 14 features lane, 2026-12-23:
  // tools/repro/features-autosave-levels.txt; before, every scenario's Autosave=1 was overridden here).
  if (!iniLines.some(([sec, k]) => sec.toLowerCase() === "experimental" && k.toLowerCase() === "autosave")) text = setIni(text, "Experimental", "Autosave", "0");
  writeFileSync(ini, text, "latin1");

  mkdirSync(join(game, "savetest"), { recursive: true });
  const dst = join(game, "savetest", "repro.sav");
  copyFileSync(save, dst);
  // A fixed file date (2026-12-17, round 9): the save screen draws each save's date, so a run-time date made two runs
  // differ. 2027-01-01 is later than any real file, so repro.sav still sorts first (newest) in the save list.
  const fixedDate = new Date("2027-01-01T00:00:00Z"); utimesSync(dst, fixedDate, fixedDate);
  const tracePath = join(game, traceName);
  if (existsSync(tracePath)) unlinkSync(tracePath);
  const fileTracePath = join(game, fileTraceName);
  if (existsSync(fileTracePath)) unlinkSync(fileTracePath);
  if (existsSync(join(agentDir, "cmd.txt"))) unlinkSync(join(agentDir, "cmd.txt"));

  const t0 = Date.now();
  process.stdout.write(agent("start", "--wait", "90"));
  const before = opt("before") ? opt("before").split(";").map((x) => x.trim()).filter(Boolean) : [];
  const script = [...before, "loadsave repro.sav", ...lines, `atframe ${frames}`, "frame", "party"].join("\n");
  const result = await run(script, wallLimit);
  if (opt("log")) writeFileSync(opt("log"), result);
  const late = result.split("\n").filter((l) => /LATE|unknown command|cannot|no such/.test(l));
  console.log(result.split("\n").filter((l) => /^(loadsave|frame|party)/.test(l)).join("\n"));
  if (late.length) { console.log("problems:\n" + late.join("\n")); code = 1; }
  console.log(`scenario: ${frames} frames in ${((Date.now() - t0) / 1000).toFixed(1)} s of wall time`);
  agent("stop");
  for (let i = 0; i < 20 && running(); i++) await sleep(500);
  mkdirSync(dirname(resolve(out)), { recursive: true });
  copyFileSync(tracePath, out);
  console.log(`trace: ${out}`);
  // Round 12 (2026-12-20): a missing trace no longer stops the copying: every trace that exists is copied first (an exe
  // without the table image lost its file trace that way), then the missing ones are reported as the error.
  const missing = [];
  for (const [o, , , file, suffix] of extra) {
    if (!existsSync(join(agentDir, file))) { missing.push(o); continue; }
    copyFileSync(join(agentDir, file), out + suffix);
    console.log(`${o}: ${out}${suffix}`);
  }
  for (const f of oddPictures()) { const to = `${out}.${f.slice(3)}`; copyFileSync(join(agentDir, f), to); unlinkSync(join(agentDir, f)); console.log(`picture saved: ${to}`); }
  if (flag("filetrace") && existsSync(fileTracePath)) {
    copyFileSync(fileTracePath, out + ".files.txt");
    console.log(`file trace: ${out}.files.txt`);
  }
  if (missing.length) throw new Error(`${missing.map((o) => "--" + o).join(", ")}: the run wrote no trace (does this exe have it?)`);
} catch (e) {
  console.error(`repro-run: ${e.message}`);
  code = 1;
  try { if (running()) agent("stop"); } catch {}
} finally {
  copyFileSync(backup, ini);
  unlinkSync(backup);
}
if (vkValidate && !vkSummary(hostLog)) code = 1;
process.exit(code);

// --vkvalidate: the validation messages this run added to summonerfix.log (modern/vk_device.cpp's vk_debug_callback logs
// "vulkan: ERROR <message>" or "vulkan: warning <message>", its first 200 per run).
function vkSummary(log) {
  const text = existsSync(log) ? readFileSync(log, "latin1") : "";
  const lines = text.split(/\r?\n/).map((l) => l.replace(/^\d\d:\d\d:\d\d\.\d{3} /, ""));
  const on = lines.some((l) => l === "vulkan: validation layer on");
  const msgs = lines.filter((l) => /^vulkan: (ERROR|warning) /.test(l));
  const errors = msgs.filter((l) => l.startsWith("vulkan: ERROR ")).length, warnings = msgs.length - errors;
  const ids = new Map();
  for (const l of msgs) {
    const id = (/\b(VUID-[\w.:-]+|UNASSIGNED-[\w.:-]+|BestPractices-[\w.:-]+|SYNC-[\w.:-]+)/.exec(l) || [, "(no id)"])[1];
    const k = `${l.startsWith("vulkan: ERROR ") ? "ERROR" : "warning"} ${id}`;
    ids.set(k, (ids.get(k) || 0) + 1);
  }
  const capped = msgs.length >= 200 ? " (the exe logs 200 at most: at least this many)" : "";
  const line = on ? `vkvalidate: ${errors} errors, ${warnings} warnings${capped}` : "vkvalidate: the validation layer did not start (no \"validation layer on\" in the log): not counted";
  console.log(line);
  writeFileSync(out + ".vkval.txt", [line, ...[...ids].sort().map(([k, n]) => `${n} ${k}`), "", ...msgs].join("\n") + "\n");
  console.log(`vkvalidate: ${out}.vkval.txt`);
  return on;
}
