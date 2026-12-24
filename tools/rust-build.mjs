// Where cargo is, and the target the Rust game is built for (shared by the tools that build Rust; tools/rust-game.mjs builds the game).
import { existsSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join } from "node:path";

export const RUST_TARGET = "x86_64-pc-windows-gnullvm";

// cargo on PATH, else in %USERPROFILE%\.cargo\bin (rustup's default), else null.
export function findCargo() {
  const onPath = spawnSync("cargo", ["--version"], { encoding: "latin1" });
  if (!onPath.error && onPath.status === 0) return "cargo";
  const c = join(process.env.USERPROFILE || process.env.HOME || "", ".cargo", "bin", "cargo.exe");
  return existsSync(c) ? c : null;
}
