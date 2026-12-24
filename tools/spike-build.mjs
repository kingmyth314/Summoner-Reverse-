// The inversion spike's build (round 5 of the Rust port, 2026-12-15; src/rust/notes/spike.md): the 64-bit player
// exe built by cargo, with a Rust entry (src/rust/game) that calls the C++ game linked as a static library.
//
//   node tools/spike-build.mjs [--from DIR] [--name NAME] [--std]      (DIR may be a --retire build: below)
//
// --std: the entry with std linked (the crate's feature std; the pathfinding crate then leaves its panic handler out),
// own target dir build/rust-game-std, default name Sum-exp-clang-x64-spike-std.
//
// 1. The C++: the objects tools/link-build.mjs compiled and listed for its last link (DIR/objs-x64.rsp; DIR defaults
//    to build/link-exp-clang-x64-rust, the `--config experimental --compiler clang --arch x64 --rust` build, which
//    must be current), without the pathfinding crate's static library, archived with llvm-ar into
//    build/spike/libsumgame.a.
// 2. The exe: `cargo build --release --offline` of src/rust/game (target dir build/rust-game). Its build.rs links the
//    archive whole, link-build's libraries, the static C++ runtime, the image base 0x400000 without large-address
//    awareness, and writes the map. The ported modules come from the pathfinding crate as an rlib.
// 3. build/spike/NAME.exe (default Sum-exp-clang-x64-spike) and its .addr (tools/addr-table.mjs, from the map), which
//    cargo cannot write: it has no step after the link.
//
// --retire (round 15 step 0, 2026-12-23): DIR may be a `link-build --retire` folder. Its link adds lld /alternatename aliases for the
// retired modules' public names, cargo features of the crate (retired_ls_common, retired_host_*) and the aliases' .addr rows; link-build
// writes all three into DIR/retire.json (empty without --retire), and this script passes the same to cargo's link (the aliases as a
// response file, build/spike/NAME.link.rsp, SUMMONER_LINK_RSP for build.rs), to the crate and to the address table. Retired cargo features
// get their own target dir (build/rust-game-r<hash>), so the normal spike's is not rebuilt. What the retired link leaves out (libjpeg's
// objects for host_jpeg, the retired units' bodies) is already absent from DIR/objs-x64.rsp.
//
// --no-cpp (round 15 stage 2, 2026-12-24; with a --retire all folder): none of the folder's compiled C++ objects goes into the archive. The link then
// succeeds only if no Rust needs a C++ symbol: the proof that the game is Rust alone. DIR still gives the features and aliases.
import { readFileSync, writeFileSync, mkdirSync, existsSync, copyFileSync, unlinkSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname, delimiter } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET, INSTRUMENTS, HOST_PARTS } from "./rust-build.mjs";
import { writeX64AddrTable } from "./addr-table.mjs";
import { createHash } from "node:crypto";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const from = resolve(opt("--from", join(repo, "build", "link-exp-clang-x64-rust")));
const std = args.includes("--std");
const name = opt("--name", "Sum-exp-clang-x64-spike" + (std ? "-std" : ""));
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "llvm-ar.exe"))) { console.error("CLANG_DIR must be llvm-mingw's bin (llvm-ar, clang)"); process.exit(2); }
const cargo = findCargo();
if (!cargo) { console.error("cargo not found"); process.exit(2); }

const out = join(repo, "build", "spike");
mkdirSync(out, { recursive: true });
const rsp = join(from, "objs-x64.rsp");
if (!existsSync(rsp)) { console.error(`${rsp} missing: run tools/link-build.mjs --config experimental --compiler clang --arch x64 --rust first`); process.exit(2); }
const objs = readFileSync(rsp, "latin1").split(/\r?\n/).map((l) => l.trim().replace(/^"|"$/g, "")).filter(Boolean);
const noCpp = args.includes("--no-cpp");
const cppObjs = objs.filter((o) => !/libpathfinding\.a$/.test(o) && !(noCpp && /[\\/]obj[\\/](?:clang_support|(?:game|vsdk|modern|experimental)_[^\\/]*)\.obj$/.test(o)));
if (noCpp) console.log(`--no-cpp: kept ${cppObjs.join(", ") || "nothing"}`);
console.log(`C++: ${cppObjs.length} objects from ${rsp} (${objs.length - cppObjs.length} ${noCpp ? "C++ objects and the Rust library" : "Rust library"} left out)`);

// 1. The archive, made new each time (llvm-ar r would keep members of objects no longer listed).
const lib = join(out, "libsumgame.a");   // empty with --no-cpp and nothing kept
if (existsSync(lib)) unlinkSync(lib);
writeFileSync(join(out, "libsumgame.rsp"), cppObjs.map((o) => `"${o}"`).join("\n") + "\n");
let r = spawnSync(join(CLANG, "llvm-ar.exe"), ["rcs", lib, `@${join(out, "libsumgame.rsp")}`], { encoding: "latin1" });
if (r.status) { console.error(`llvm-ar failed\n${r.stdout}${r.stderr}`); process.exit(1); }

// 2. cargo, offline: the crates come only from Cargo.lock and the local registry cache.
// The data groups the C++ objects were built with (round 13, 2026-12-21: --rust turns them all on): the same cargo features of the
// pathfinding crate, read from the build's defines.txt, or the C++ refers to data no Rust object defines.
const builtDefines = existsSync(join(from, "defines.txt")) ? readFileSync(join(from, "defines.txt"), "latin1").split("|")[0].split(/\s+/) : [];
const dataFeatures = builtDefines
  .map((d) => /^RUST_DATA_(\w+)_(AUTO|HAND)$/.exec(d)).filter(Boolean).map((m) => `pathfinding/data_${m[1].toLowerCase()}_${m[2].toLowerCase()}`);
// Round 14 (2026-12-22): the instruments' features, likewise from their defines (RUST_TRACES_A ...: rust-build.mjs INSTRUMENTS).
const instrumentFeatures = [...INSTRUMENTS, ...HOST_PARTS].filter(([d]) => builtDefines.includes("RUST_" + d)).map(([, f]) => "pathfinding/" + f);
// Round 15 step 0: the --retire link's additions, from link-build (DIR/retire.json). A folder linked with --retire before link-build wrote
// the file is refused: its aliases are unknown here.
const retireFile = join(from, "retire.json");
const retire = existsSync(retireFile) ? JSON.parse(readFileSync(retireFile, "utf8")) : { modules: [], features: [], aliases: [], linkArgs: [] };
if (!existsSync(retireFile) && builtDefines.some((d) => /_RETIRED$/.test(d))) { console.error(`${from} is a --retire build without retire.json: relink it with this tools/link-build.mjs`); process.exit(2); }
if (retire.modules.length) console.log(`--retire: ${retire.modules.length} modules, ${retire.aliases.length} aliases, cargo features ${retire.features.join(",") || "none"}`);
const features = [...(std ? ["std"] : []), ...dataFeatures, ...instrumentFeatures, ...retire.features.map((f) => "pathfinding/" + f)];
if (dataFeatures.length) console.log(`data groups: ${dataFeatures.length} cargo features from ${join(from, "defines.txt")}`);
const targetDir = join(repo, "build", (std ? "rust-game-std" : "rust-game") + (retire.features.length ? "-r" + createHash("sha1").update(retire.features.join(",")).digest("hex").slice(0, 6) : ""));
const map = join(out, `${name}.map`);
// The aliases as a response file for the clang driver (thousands of arguments); none for a normal build, whose link line stays as it was.
const linkRsp = join(out, `${name}.link.rsp`);
if (retire.linkArgs.length) writeFileSync(linkRsp, retire.linkArgs.map((a) => `"${a}"`).join("\n") + "\n");
r = spawnSync(cargo, ["build", "--release", "--offline", "--target", RUST_TARGET, ...(features.length ? ["--features", features.join(",")] : [])], {
  cwd: join(repo, "src", "rust", "game"), encoding: "latin1", maxBuffer: 1 << 28,
  env: { ...process.env, CARGO_TARGET_DIR: targetDir, SUMMONER_CPP_LIB_DIR: out, SUMMONER_MAP: map, ...(retire.linkArgs.length ? { SUMMONER_LINK_RSP: linkRsp } : {}),
    // rustc links with x86_64-w64-mingw32-clang, looked up on PATH
    PATH: `${CLANG}${delimiter}${process.env.PATH}` },
});
const text = (r.stdout || "") + (r.stderr || "");
writeFileSync(join(out, `cargo${std ? "-std" : ""}.txt`), text);
if (r.status) { console.error(`cargo build failed (exit ${r.status}; ${join(out, "cargo.txt")})\n${text.slice(-6000)}`); process.exit(1); }

// 3. The exe and its address table.
const built = join(targetDir, RUST_TARGET, "release", "summoner.exe");
const exe = join(out, `${name}.exe`);
copyFileSync(built, exe);
const pe = readFileSync(exe), at = pe.readUInt32LE(0x3c);
const base = pe.readBigUInt64LE(at + 24 + 24), chars = pe.readUInt16LE(at + 0x16), dllChars = pe.readUInt16LE(at + 24 + 70);
console.log(`image base 0x${base.toString(16)}, large-address aware ${chars & 0x20 ? "yes (wrong)" : "no"}, high-entropy VA ${dllChars & 0x20 ? "yes (wrong)" : "no"}`);
if (base !== 0x400000n || chars & 0x20 || dllChars & 0x20) { console.error("the exe's PE header is not link-build's"); process.exit(1); }
if (existsSync(join(repo, "build", "hybrid-all", "hybrid-addrs.txt")) && existsSync(map)) {
  const n = writeX64AddrTable(repo, map, join(out, `${name}.addr`), retire.aliases);
  console.log(`address table: ${n} symbols (${name}.addr, against base 0x400000)`);
} else console.log("no address table: build/hybrid-all/hybrid-addrs.txt or the map missing");
console.log(`-> ${exe}`);
