// The link line of the game's exe: the system libraries and the image below 2 GB, which the 32-bit offsets kept from the game's files need.
//   SUMMONER_MAP   (optional) where the linker writes its map; tools/rust-game.mjs makes the test harness's address table from it
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=SUMMONER_MAP");
    for l in ["user32", "gdi32", "winmm", "advapi32", "shell32", "ole32", "dsound", "dinput", "dxguid", "opengl32", "glu32", "comdlg32", "version", "msacm32"] {
        println!("cargo:rustc-link-lib=dylib={l}");
    }
    // lld's MinGW driver has no --disable-large-address-aware, but passes -Xlink options to its COFF linker.
    for a in ["-Wl,--image-base,0x400000", "-Wl,-Xlink=-largeaddressaware:no", "-Wl,--disable-high-entropy-va",
        // Functions nothing calls stay in: the test tools call many of the original's functions by address (rustc asks for --gc-sections).
        "-Wl,--no-gc-sections",
        // The two values NVIDIA's and AMD's drivers look for (src/main.rs), as data. -Xlinker, because -Wl would split them at the comma.
        "-Xlinker", "-Xlink=-export:NvOptimusEnablement,DATA", "-Xlinker", "-Xlink=-export:AmdPowerXpressRequestHighPerformance,DATA"] {
        println!("cargo:rustc-link-arg-bins={a}");
    }
    if let Ok(map) = std::env::var("SUMMONER_MAP") {
        println!("cargo:rustc-link-arg-bins=-Wl,-Map={map}");
    }
}
