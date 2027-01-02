// Plays the setup program (tools/installer.mjs) through against made-up copies of Summoner: small files with the right headers, no game data.
//   node tools/installer-test.mjs [--setup EXE]    needs about 300 MB in the temp folder for a moment; everything happens below one folder there
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, existsSync, readdirSync, statSync, copyFileSync, rmSync } from "node:fs";
import { spawnSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { tmpdir } from "node:os";
import { join, resolve, dirname, relative } from "node:path";
import { fileURLToPath } from "node:url";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), ".."), args = process.argv.slice(2), i = args.indexOf("--setup");
const SETUP = resolve(i >= 0 ? args[i + 1] : join(repo, "build/rust/Summoner-setup.exe"));
if (!existsSync(SETUP)) { console.error(`${SETUP} is missing: node tools/installer.mjs`); process.exit(2); }
const T = mkdtempSync(join(tmpdir(), "summoner-setup-test-"));
let bad = 0, n = 0;
const ok = (what, c, more = "") => { n++; if (!c) bad++; console.log(`${c ? "ok  " : "FAIL"} ${what}${c ? "" : `   ${more}`}`); };
const run = (...a) => { const r = spawnSync(a[0].endsWith?.(".exe") ? a.shift() : SETUP, a, { encoding: "utf8", cwd: T }); return { code: r.status, text: (r.stdout + r.stderr).trim() }; };
const sha = (f) => createHash("sha256").update(readFileSync(f)).digest("hex");
const list = (d, b = d) => readdirSync(d, { withFileTypes: true }).flatMap((e) => e.isDirectory() ? list(join(d, e.name), b) : [`${relative(b, join(d, e.name))} ${statSync(join(d, e.name)).size} ${sha(join(d, e.name))}`]).sort().join("\n");
const ARCHIVES = ["tables", "summoner", "chars", "items", "effects", "music", "sounds", "cutscene", "levelm", "levele", "levelt"].map((x) => `${x}.vpp`);
function archive(size) { const b = Buffer.alloc(size, 7); [0x51890ace, 1, 3, size].forEach((v, k) => b.writeUInt32LE(v, 4 * k)); return b; }
function copy(name) {
  const d = join(T, name); mkdirSync(join(d, "data", "movies"), { recursive: true }); mkdirSync(join(d, "savegame"));
  ARCHIVES.forEach((a, k) => writeFileSync(join(d, a), archive(2048 * (k + 1))));
  const p = Buffer.alloc(1024); p.write("MZ"); p.writeUInt32LE(0x80, 0x3c); p.write("PE\0\0", 0x80); p.writeUInt16LE(0x14c, 0x84); writeFileSync(join(d, "Sum.exe"), p);
  writeFileSync(join(d, "data", "movies", "a b.bik"), "movie"); writeFileSync(join(d, "savegame", "one.sav"), "save"); return d;
}
try {
  const G = "Summoner-x64.exe", links = join(T, "links"); mkdirSync(links);
  // beside the original
  const a = copy("Beside (the original) é"), before = list(a);
  let r = run("-check", a); ok("check: an untouched copy", r.code === 0 && /new game: Absent/.test(r.text) && /another version/.test(r.text) && list(a) === before, r.text);
  r = run("-install", a, "-shortcut", links); ok("install beside", r.code === 0 && existsSync(join(a, G)), r.text);
  const made = list(a).split("\n"), put = before.split("\n").filter((l) => !made.includes(l));
  ok("the original's files are unchanged", put.length === 0, put.join()); ok("three files were added", made.length === before.split("\n").length + 3, made.join("\n"));
  ok("the shortcut is there", existsSync(join(links, "Summoner (64-bit).lnk")));
  const game = sha(join(a, G)); r = run("-check", a); ok("check: the same version", /new game: Same/.test(r.text), r.text);
  writeFileSync(join(a, G), "older"); r = run("-check", a); ok("check: an older version", /new game: Older/.test(r.text), r.text);
  r = run("-install", a); ok("update", r.code === 0 && sha(join(a, G)) === game, r.text);
  // the game is running
  copyFileSync(join(process.env.SystemRoot, "System32", "PING.EXE"), join(a, G)); const p = spawn(join(a, G), ["-n", "30", "127.0.0.1"], { stdio: "ignore" }); await new Promise((f) => setTimeout(f, 700));
  r = run("-install", a); ok("a running game is not replaced, and it says so", r.code !== 0 && /close it/.test(r.text) && !existsSync(join(a, `${G}.new`)), r.text);
  r = run("-remove", a); ok("a running game is not removed", r.code !== 0 && /close it/.test(r.text), r.text);
  const gone = new Promise((f) => p.on("exit", f)); p.kill(); await gone; await new Promise((f) => setTimeout(f, 300));
  writeFileSync(join(a, "savegame", "two.sav"), "new save"); r = run("-remove", a);
  ok("remove: as before, plus the new save", r.code === 0 && list(a).split("\n").filter((l) => !/two\.sav/.test(l)).join("\n") === before && existsSync(join(a, "savegame", "two.sav")), r.text + "\n" + list(a));
  ok("the shortcut is gone", !existsSync(join(links, "Summoner (64-bit).lnk")));
  // a separate copy
  const b = copy("from"), was = list(b), to = join(T, "own", "Summoner"); r = run("-install", b, "-to", to);
  ok("a separate copy", r.code === 0 && sha(join(to, G)) === game && list(b) === was, r.text); ok("with data and saves", existsSync(join(to, "data/movies/a b.bik")) && existsSync(join(to, "savegame/one.sav")));
  r = run("-install", b, "-to", to); ok("not into a folder that holds something", r.code !== 0 && /something in this folder/.test(r.text), r.text);
  r = run("-install", to); ok("the copy can be updated by itself", r.code === 0, r.text);
  writeFileSync(join(to, "tables.vpp"), archive(4096)); r = run("-remove", to);
  ok("removing it leaves what was changed or made since", r.code === 0 && readdirSync(to).sort().join() === "savegame,tables.vpp", readdirSync(to).join());
  const inner = join(b, "inner"); r = run("-install", b, "-to", inner); ok("not into the original's own folder", r.code !== 0 && !existsSync(inner), r.text);
  const half = join(T, "half"); mkdirSync(half); writeFileSync(join(half, "Summoner-x64-setup.txt"), "separate=1\r\nunfinished=1\r\nfile=5 tables.vpp\r\nfile=4 ..\\outside.txt\r\n"); writeFileSync(join(half, "tables.vpp"), "ha"); writeFileSync(join(T, "outside.txt"), "safe");
  r = run("-install", b, "-to", half); ok("half a copy is made whole", r.code === 0 && run("-check", half).code === 0, r.text);
  r = run("-remove", half); ok("and removed with its folder; nothing outside is touched", r.code === 0 && existsSync(join(half, "savegame/one.sav")) && existsSync(join(T, "outside.txt")), r.text);
  // a copy that fails on the way (a file that another program holds) leaves nothing behind
  const h = copy("held"), hold = spawn("powershell.exe", ["-NoProfile", "-Command", `$f = [IO.File]::Open('${join(h, "savegame", "one.sav")}', 'Open', 'Read', 'None'); 'held'; Start-Sleep 20`]); await new Promise((f) => hold.stdout.once("data", f));
  const away = join(T, "away"); r = run("-install", h, "-to", away); ok("a failed copy leaves nothing behind", r.code !== 0 && /one\.sav could not be copied/.test(r.text) && !existsSync(away), r.text); hold.kill();
  // refusals
  const c = copy("cut"); writeFileSync(join(c, "levelm.vpp"), archive(8192).subarray(0, 8000)); r = run("-install", c); ok("an archive cut short is refused", r.code !== 0 && /cut short: levelm\.vpp/.test(r.text) && !existsSync(join(c, G)), r.text);
  const d = copy("no original"); rmSync(join(d, "Sum.exe")); r = run("-install", d); ok("without the original program it is refused", r.code !== 0 && /Missing: Sum\.exe/.test(r.text) && !existsSync(join(d, G)), r.text);
  r = run("-install", join(T, "nowhere")); ok("a folder that is not there", r.code !== 0, r.text); r = run("-instal", a); ok("an unknown option shows the help", r.code !== 0 && /-install DIR/.test(r.text), r.text); r = run("-install"); ok("an option without its folder", r.code !== 0 && /needs a folder/.test(r.text), r.text);
  // write-protected
  const e = copy("locked"), user = `${process.env.USERDOMAIN}\\${process.env.USERNAME}`; spawnSync("icacls", [e, "/deny", `${user}:(WD,AD)`]);
  r = run("-check", e); ok("write protection is seen", /write-protected/.test(r.text), r.text); r = run("-install", e); ok("and reported", r.code !== 0 && /could not be written/.test(r.text), r.text);
  const f = join(T, "from-locked"); r = run("-install", e, "-to", f); ok("a separate copy works from there", r.code === 0 && existsSync(join(f, G)), r.text); spawnSync("icacls", [e, "/remove:d", user]);
  // a damaged setup program
  const broken = join(T, "broken.exe"), x = readFileSync(SETUP); x[Math.floor(x.length / 2)] ^= 0x55; writeFileSync(broken, x);
  r = run(broken, "-install", b); ok("a damaged setup installs nothing", r.code !== 0 && /damaged/.test(r.text) && !existsSync(join(b, G)), r.text);
} finally { rmSync(T, { recursive: true, force: true }); }
console.log(`${n - bad} of ${n} passed`); process.exit(bad ? 1 : 0);
