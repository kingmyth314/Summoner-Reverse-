// The Rust pilot's library build, shared by tools/link-build.mjs (--rust / --rust-check) and tools/pfgeom-difftest.mjs
// (docs/future/rust-port.md, 2026-12-12): `cargo build --release --target x86_64-pc-windows-gnullvm` in
// src/rust/pfgeom, with the target folder build/rust-pfgeom. Returns the static library's path; ends the process with
// a clear message when cargo or the target is missing. cargo is looked up on PATH, then in %USERPROFILE%\.cargo\bin
// (rustup's default). `features`: the crate's experiment features (pfgeom-difftest.mjs --features), never for the game.
import { existsSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join } from "node:path";

export const RUST_TARGET = "x86_64-pc-windows-gnullvm";

export function findCargo() {
  const onPath = spawnSync("cargo", ["--version"], { encoding: "latin1" });
  if (!onPath.error && onPath.status === 0) return "cargo";
  const home = process.env.USERPROFILE || process.env.HOME || "";
  const c = join(home, ".cargo", "bin", "cargo.exe");
  return existsSync(c) ? c : null;
}

export function cargoBuildPfgeom(repo, features = "") {
  const cargo = findCargo();
  if (!cargo) {
    console.error("--rust: cargo not found (on PATH or in %USERPROFILE%\\.cargo\\bin). Install Rust with rustup, then " +
      `\`rustup target add ${RUST_TARGET}\` (docs/future/rust-port.md).`);
    process.exit(2);
  }
  const targetDir = join(repo, "build", "rust-pfgeom");
  const r = spawnSync(cargo, ["build", "--release", "--target", RUST_TARGET, ...(features ? ["--features", features] : [])], {
    cwd: join(repo, "src", "rust", "pfgeom"), encoding: "latin1", env: { ...process.env, CARGO_TARGET_DIR: targetDir },
  });
  const text = (r.stdout || "") + (r.stderr || "");
  if (r.error || r.status !== 0) {
    console.error(`--rust: cargo build failed (exit ${r.status})\n${text}`);
    if (/target may not be installed|can't find crate for `core`/.test(text)) console.error(`(rustup target add ${RUST_TARGET})`);
    process.exit(1);
  }
  const lib = join(targetDir, RUST_TARGET, "release", "libpfgeom.a");
  if (!existsSync(lib)) { console.error(`--rust: cargo built no ${lib}`); process.exit(1); }
  return lib;
}
