// Builds the 64-bit game, which is Rust alone since round 16 (2026-12-24), and the address table the test tools need.
//   node tools/rust-game.mjs [--name NAME]      -> build/rust/NAME.exe, .map, .addr (default NAME: Summoner-x64)
//   node tools/rust-game.mjs --test             the unit tests (cargo test --lib of src/rust/pathfinding)
// The build itself is `cargo build --release` in src/rust/game (its .cargo/config.toml names the target); this script adds the linker's folder to
// PATH, checks the exe's header and writes NAME.addr (tools/addr-table.mjs; agent commands with a Sum.exe address need it, a player does not).
// Needs cargo and CLANG_DIR (llvm-mingw's bin, for its linker); no C++ is compiled.
import { readFileSync, mkdirSync, existsSync, copyFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { homedir } from "node:os";
import { join, resolve, dirname, delimiter } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";
import { writeX64AddrTable } from "./addr-table.mjs";

/** The names a 64-bit exe exports from sections that hold no code, each with the 32-bit value there. */
function peExports(pe, h) {
  const sections = [], first = h + 24 + pe.readUInt16LE(h + 20);
  for (let i = 0; i < pe.readUInt16LE(h + 6); i++) {
    const s = first + 40 * i;
    sections.push({ va: pe.readUInt32LE(s + 12), size: pe.readUInt32LE(s + 16), raw: pe.readUInt32LE(s + 20), code: (pe.readUInt32LE(s + 36) & 0x20000020) !== 0 });
  }
  const find = (rva) => sections.find((s) => rva >= s.va && rva < s.va + s.size), at = (rva) => rva - find(rva).va + find(rva).raw;
  const dir = pe.readUInt32LE(h + 24 + 112), found = new Map();
  if (!dir) return found;
  const d = at(dir), funcs = at(pe.readUInt32LE(d + 28)), names = at(pe.readUInt32LE(d + 32)), ords = at(pe.readUInt32LE(d + 36));
  for (let i = 0; i < pe.readUInt32LE(d + 24); i++) {
    const p = at(pe.readUInt32LE(names + 4 * i)), rva = pe.readUInt32LE(funcs + 4 * pe.readUInt16LE(ords + 2 * i)), s = find(rva);
    if (s && !s.code) found.set(pe.toString("latin1", p, pe.indexOf(0, p)), pe.readUInt32LE(at(rva)));
  }
  return found;
}

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2), at = args.indexOf("--name"), name = at >= 0 ? args[at + 1] : "Summoner-x64";
const clang = process.env.CLANG_DIR, cargo = findCargo();
if (!clang || !existsSync(join(clang, "x86_64-w64-mingw32-clang.exe"))) { console.error("CLANG_DIR must be llvm-mingw's bin (its linker)"); process.exit(2); }
if (!cargo) { console.error("cargo not found (install Rust: docs/quickstart.md)"); process.exit(2); }
if (args.includes("--test")) {
  // Each test runs one module; what the others define stays unresolved in the test program, hence -force:unresolved.
  const t = spawnSync(cargo, ["test", "--lib", "--release", "--locked", "--target", RUST_TARGET], {
    cwd: join(repo, "src", "rust", "pathfinding"), stdio: "inherit",
    env: { ...process.env, CARGO_TARGET_DIR: join(repo, "build", "rust-test"), RUSTFLAGS: "-C link-arg=-Wl,-Xlink=-force:unresolved", PATH: `${clang}${delimiter}${process.env.PATH}`,
      CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER: "x86_64-w64-mingw32-clang" },
  });
  process.exit(t.status ?? 1);
}
const out = join(repo, "build", "rust"), target = join(repo, "build", "rust-game"), map = join(out, `${name}.map`), exe = join(out, `${name}.exe`);
mkdirSync(out, { recursive: true });
// The compiler writes the source files' paths into the exe (panic messages, line numbers). These options take the folders of this computer out of them
// (2027-01-01); the last matching one wins, so the repository comes after the home folder it may lie in.
const remap = [[homedir(), "home"], [process.env.CARGO_HOME, "cargo"], [process.env.RUSTUP_HOME, "rustup"], [repo, "summoner"]].filter(([from]) => from).flatMap(([from, to]) => ["--remap-path-prefix", `${from}=${to}`]);
const r = spawnSync(cargo, ["build", "--release", "--locked"], {
  cwd: join(repo, "src", "rust", "game"), stdio: "inherit",
  env: { ...process.env, CARGO_TARGET_DIR: target, SUMMONER_MAP: map, CARGO_ENCODED_RUSTFLAGS: remap.join("\x1f"), PATH: `${clang}${delimiter}${process.env.PATH}` },
});
if (r.status) { console.error(`cargo build failed (exit ${r.status})`); process.exit(1); }
copyFileSync(join(target, RUST_TARGET, "release", "summoner.exe"), exe);
const pe = readFileSync(exe), leak = [homedir(), repo].find((p) => [p, p.replace(/\\/g, "/"), p.replace(/\\/g, "\\\\")].some((s) => pe.includes(Buffer.from(s, "latin1")) || pe.includes(Buffer.from(s, "utf16le"))));
if (leak) { console.error(`the exe names a folder of this computer: ${leak}`); process.exit(1); }
const h = pe.readUInt32LE(0x3c), base = pe.readBigUInt64LE(h + 48);
if (base !== 0x400000n || pe.readUInt16LE(h + 22) & 0x20 || pe.readUInt16LE(h + 94) & 0x20) { console.error("the exe is not placed below 2 GB: wrong header"); process.exit(1); }
// The two exported values that make NVIDIA's and AMD's drivers use the strong graphics chip (src/rust/game/src/main.rs): both there, both 1.
const exported = peExports(pe, h);
for (const s of ["NvOptimusEnablement", "AmdPowerXpressRequestHighPerformance"])
  if (exported.get(s) !== 1) { console.error(`the exe does not export ${s} = 1 as data`); process.exit(1); }
if (existsSync(join(repo, "build", "hybrid-all", "hybrid-addrs.txt"))) {
  const names = readFileSync(join(repo, "tools", "rust-names.tsv"), "utf8").split(/\r?\n/).filter(Boolean).map((l) => l.split("\t"));
  console.log(`address table: ${writeX64AddrTable(repo, map, join(out, `${name}.addr`), names.map(([q, rs]) => [q, "", rs]))} symbols (${name}.addr)`);
} else console.log("no address table: build/hybrid-all/hybrid-addrs.txt is missing (only the test tools need it)");
console.log(`-> ${exe}`);
