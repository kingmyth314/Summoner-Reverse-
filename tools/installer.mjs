// Builds the setup program that adds the 64-bit game to a player's own copy of Summoner (docs/installer.md).
//   node tools/installer.mjs [--game EXE] [--version V] [--name NAME]   -> build/rust/NAME.exe (default Summoner-setup) and NAME.exe.sha256
//   node tools/installer.mjs --test                                     the unit tests
// --game: the exe to pack (default build/rust/Summoner-x64.exe, made by tools/rust-game.mjs); what is packed is a copy without the symbols only
// the test tools need. Needs cargo and CLANG_DIR, as rust-game.mjs does. Publishes nothing.
import { readFileSync, writeFileSync, mkdirSync, existsSync, copyFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { homedir } from "node:os";
import { join, resolve, dirname, delimiter } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), ".."), out = join(repo, "build", "rust"), crate = join(repo, "src", "rust", "installer");
const args = process.argv.slice(2), opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const clang = process.env.CLANG_DIR, cargo = findCargo();
const fail = (t) => { console.error(t); process.exit(1); };
if (!clang || !existsSync(join(clang, "x86_64-w64-mingw32-clang.exe"))) fail("CLANG_DIR must be llvm-mingw's bin (its linker)");
if (!cargo) fail("cargo not found (install Rust: docs/quickstart.md)");
const remap = [[homedir(), "home"], [process.env.CARGO_HOME, "cargo"], [process.env.RUSTUP_HOME, "rustup"], [repo, "summoner"]].filter(([p]) => p).flatMap(([p, n]) => ["--remap-path-prefix", `${p}=${n}`]);
const env = { ...process.env, CARGO_TARGET_DIR: join(repo, "build", "rust-setup"), PATH: `${clang}${delimiter}${process.env.PATH}`, CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER: "x86_64-w64-mingw32-clang",
  CARGO_ENCODED_RUSTFLAGS: ["-C", "target-feature=+crt-static", ...remap].join("\x1f") };
const run = (...a) => { const r = spawnSync(cargo, [...a, "--release", "--locked", "--target", RUST_TARGET], { cwd: crate, stdio: "inherit", env }); if (r.status) fail(`cargo ${a[0]} failed (exit ${r.status})`); };
delete env.SUMMONER_PAYLOAD;
if (args.includes("--test")) { run("test"); process.exit(0); }

/** An exe that is given to others names no folder of this computer. */
function clean(file) {
  const b = readFileSync(file), bad = [homedir(), repo].find((p) => [p, p.replace(/\\/g, "/"), p.replace(/\\/g, "\\\\")].some((s) => b.includes(Buffer.from(s, "latin1")) || b.includes(Buffer.from(s, "utf16le"))));
  if (bad) fail(`${file} names a folder of this computer: ${bad}`);
  return b;
}
/** The DLLs in an exe's import table. */
function imports(pe) {
  const h = pe.readUInt32LE(0x3c), n = pe.readUInt16LE(h + 6), first = h + 24 + pe.readUInt16LE(h + 20), v = [];
  const at = (rva) => { for (let i = 0; i < n; i++) { const s = first + 40 * i, a = pe.readUInt32LE(s + 12); if (rva >= a && rva < a + pe.readUInt32LE(s + 16)) return rva - a + pe.readUInt32LE(s + 20); } throw new Error("rva"); };
  for (let d = at(pe.readUInt32LE(h + 24 + 120)); pe.readUInt32LE(d + 12); d += 20) { const p = at(pe.readUInt32LE(d + 12)); v.push(pe.toString("latin1", p, pe.indexOf(0, p)).toLowerCase()); }
  return v;
}
const game = resolve(opt("--game", join(out, "Summoner-x64.exe"))), name = opt("--name", "Summoner-setup"), now = new Date();
const version = opt("--version", [now.getFullYear(), now.getMonth() + 1, now.getDate()].map((x) => String(x).padStart(2, "0")).join("."));
if (!existsSync(game)) fail(`${game} is missing: node tools/rust-game.mjs makes it`);
mkdirSync(out, { recursive: true });
const pack = join(out, `${name}-game.exe`);
if (spawnSync(join(clang, "llvm-strip.exe"), ["--strip-all", "-o", pack, game], { stdio: "inherit" }).status) fail("llvm-strip failed");
clean(pack);
Object.assign(env, { SUMMONER_PAYLOAD: pack, SUMMONER_VERSION: version });
run("build");
const exe = join(out, `${name}.exe`);
copyFileSync(join(env.CARGO_TARGET_DIR, RUST_TARGET, "release", "summoner-setup.exe"), exe);
const b = clean(exe), own = imports(b).filter((d) => !/^(api-ms-win-.*|kernel32|ntdll|user32|advapi32|shell32|ole32|combase|comctl32|comdlg32|bcrypt|bcryptprimitives|cabinet|ws2_32|userenv|msvcrt|ucrtbase)(\.dll)?$/.test(d));
if (own.length) fail(`the setup program needs DLLs that are not part of Windows: ${own.join(", ")}`);
const sha = createHash("sha256").update(b).digest("hex");
writeFileSync(`${exe}.sha256`, `${sha}  ${name}.exe\n`);
console.log(`-> ${exe}\n   version ${version}, ${(b.length / 1e6).toFixed(1)} MB (the game without symbols: ${(readFileSync(pack).length / 1e6).toFixed(1)} MB), sha256 ${sha}`);
