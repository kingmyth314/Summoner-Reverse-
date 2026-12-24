// The Rust library build (docs/future/rust-port.md), shared by tools/link-build.mjs (--rust / --rust-check),
// tools/pfgeom-difftest.mjs and tools/pathfinding-replay.mjs: `cargo build --release --target
// x86_64-pc-windows-gnullvm` in src/rust/pathfinding. Returns the static library's path; ends the process with a
// clear message when cargo or the target is missing. cargo is looked up on PATH, then in %USERPROFILE%\.cargo\bin
// (rustup's default).
//
// Options: `features` (the crate's experiment features, never for the game), `pfgeomOnly` (the geometry module
// without the search module: the pilot's difftest does not link the search's C++ globals and shims). Each feature
// set gets its own target folder under build/ (build/rust-pathfinding, build/rust-pfgeom-only, ...), so a test build
// never replaces the library the game links.
//
// 2026-12-12: was tools/rust-pfgeom.mjs (cargoBuildPfgeom) while the crate held only the pilot (src/rust/pfgeom).
import { existsSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join } from "node:path";

export const RUST_TARGET = "x86_64-pc-windows-gnullvm";

// Round 14 stage 1 (2026-12-22, src/rust/notes/round14-plan.md): the instruments in Rust, [C++ define without RUST_, cargo feature
// of the pathfinding crate]. link-build sets both with --rust, --rust-check and --retire; spike-build maps the define back to the feature.
export const INSTRUMENTS = [
  ["TRACES_A", "traces_a"],       // screen_trace, gr_trace, pix_trace
  ["TRACES_B", "traces_b"],       // sound_trace, file_trace, globals_image, startup_lists, experimental/repro
  ["TABLE_IMAGE", "table_image"], // table_image
  ["DS_TRACE", "ds_trace"],       // ds_shims.cpp's DsTrace half
  ["GL_TRACE", "gl_trace"],       // gl_shims.cpp's GlTrace half
  ["REPRO_HOST", "repro_host"],   // round 15 (harness): repro.cpp's rand, clock, alloc note, planted crash; host_trace.cpp
];

// Round 14 stage 2 (2026-12-22, src/rust/notes/round14-plan.md "Stage 2"): the host parts in Rust, [C++ define without RUST_, cargo
// feature, lane]. As INSTRUMENTS: link-build sets both with --rust, --rust-check and --retire (the C++ goes cpp_* under the define,
// notes/host-cnames.md; [Debug] RustHost picks the side at run time); spike-build maps the define back to the feature. Each part also
// has a --retire row host_<part> (define RUST_HOST_<PART>_RETIRED; most with the cargo feature retired_host_<part>: the Rust then calls no
// cpp_*). The fourth field "vk": only in a build with the Vulkan SDK (VULKAN_SDK, link-build's MODERN_VULKAN), as the C++ renderer.
export const HOST_PARTS = [
  ["HOST_DS", "host_ds", "ds2"],                // ds_shims.cpp's forwarding: proxies, ACM, mmio, the timer
  ["HOST_GL", "host_gl", "gl2"],                // gl_shims.cpp's 47 forwarding shims, GetString, gr_opengl_set_pixel_format
  ["HOST_DISPLAY", "host_display", "display"],  // display.cpp, gamma.cpp, host.cpp
  ["HOST_KEYS", "host_keys", "keys"],           // keys.cpp, experimental/controller.cpp
  ["HOST_MOVIES", "host_movies", "movies"],     // bink.cpp, movie_play, movie_blit_frame
  ["HOST_VK_DEVICE", "host_vk_device", "vk_a", "vk"], // vk_device.cpp, vk_post.cpp, the shaders
  ["HOST_VK_DRAW", "host_vk_draw", "vk_b", "vk"],     // vk_dispatch, vk_draw, vk_tcache, vk_scene_level, vk_scene_mesh
  ["HOST_FEATURES", "host_features", "features"], // experimental/ except controller.cpp and repro.cpp
  ["HOST_JPEG", "host_jpeg", "jpeg"],           // libjpeg 6b's compression path (option A)
];

export function findCargo() {
  const onPath = spawnSync("cargo", ["--version"], { encoding: "latin1" });
  if (!onPath.error && onPath.status === 0) return "cargo";
  const home = process.env.USERPROFILE || process.env.HOME || "";
  const c = join(home, ".cargo", "bin", "cargo.exe");
  return existsSync(c) ? c : null;
}

export function cargoBuildRust(repo, { features = "", pfgeomOnly = false, tag: ownTag } = {}) {
  const cargo = findCargo();
  if (!cargo) {
    console.error("--rust: cargo not found (on PATH or in %USERPROFILE%\\.cargo\\bin). Install Rust with rustup, then " +
      `\`rustup target add ${RUST_TARGET}\` (docs/future/rust-port.md).`);
    process.exit(2);
  }
  // tag: link-build's name for a long feature list (--data, round 13), so the folder's path stays short.
  const tag = ownTag ?? (pfgeomOnly ? "rust-pfgeom-only" : "rust-pathfinding") + (features ? "-" + features.replace(/[^a-z0-9_]+/gi, "-") : "");
  const targetDir = join(repo, "build", tag);
  const args = ["build", "--release", "--target", RUST_TARGET];
  if (pfgeomOnly) args.push("--no-default-features");
  if (features) args.push("--features", features);
  const r = spawnSync(cargo, args, {
    cwd: join(repo, "src", "rust", "pathfinding"), encoding: "latin1", env: { ...process.env, CARGO_TARGET_DIR: targetDir },
  });
  const text = (r.stdout || "") + (r.stderr || "");
  if (r.error || r.status !== 0) {
    console.error(`--rust: cargo build failed (exit ${r.status})\n${text}`);
    if (/target may not be installed|can't find crate for `core`/.test(text)) console.error(`(rustup target add ${RUST_TARGET})`);
    process.exit(1);
  }
  const lib = join(targetDir, RUST_TARGET, "release", "libpathfinding.a");
  if (!existsSync(lib)) { console.error(`--rust: cargo built no ${lib}`); process.exit(1); }
  return lib;
}
