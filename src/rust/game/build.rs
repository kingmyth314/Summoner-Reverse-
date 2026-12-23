// The link line of the spike exe (src/rust/notes/spike.md): what tools/link-build.mjs passes to clang++ for the
// 64-bit build, given to rustc's linker (llvm-mingw's clang driver) instead. tools/spike-build.mjs sets the two
// variables; paths come only from them.
//   SUMMONER_CPP_LIB_DIR  the folder with libsumgame.a (the C++ game: link-build's objects without the Rust library)
//   SUMMONER_MAP          where the linker writes its map (tools/spike-build.mjs makes the .addr from it)
//   SUMMONER_LINK_RSP     (only for a --retire build; round 15 step 0, 2026-12-23) a response file of link-build's /alternatename
//                         aliases for the retired modules' names (DIR/retire.json), passed to the linker as @file
use std::env;

fn main() {
    println!("cargo:rerun-if-env-changed=SUMMONER_CPP_LIB_DIR");
    println!("cargo:rerun-if-env-changed=SUMMONER_MAP");
    let Ok(dir) = env::var("SUMMONER_CPP_LIB_DIR") else {
        panic!("SUMMONER_CPP_LIB_DIR is not set: build with tools/spike-build.mjs");
    };
    println!("cargo:rerun-if-changed={dir}/libsumgame.a");
    println!("cargo:rustc-link-search=native={dir}");
    // Every object, as link-build links them: an archive member nothing refers to (a unit reached only through its
    // static constructors) would otherwise be left out without an error.
    println!("cargo:rustc-link-lib=static:+whole-archive,-bundle=sumgame");
    // link-build's -l list (and -mwindows' own).
    for l in ["user32", "gdi32", "winmm", "advapi32", "shell32", "ole32", "wsock32", "ddraw", "dsound", "dinput", "dxguid",
        "opengl32", "glu32", "comdlg32", "version", "rasapi32", "wininet", "msacm32"] {
        println!("cargo:rustc-link-lib=dylib={l}");
    }
    // The C++ runtime, statically (link-build: clang++ -static). rustc links with the C driver and -nolibc, so libc++
    // is named here, by file name: rustc's -Bdynamic before its own libraries would otherwise pick libc++.dll.a.
    for a in ["-l:libc++.a", "-l:libunwind.a",
        // The image below 2 GB (the PTR32 fields, docs/future/modern-port.md) at link-build's base. lld's MinGW driver
        // has no --disable-large-address-aware, but passes -Xlink options to its COFF linker (link-build patches the
        // PE header instead).
        "-Wl,--image-base,0x400000", "-Wl,-Xlink=-largeaddressaware:no", "-Wl,--disable-high-entropy-va",
        // lld's MinGW default, which link-build gets; rustc adds --gc-sections.
        "-Wl,--no-gc-sections"] {
        println!("cargo:rustc-link-arg-bins={a}");
    }
    println!("cargo:rerun-if-env-changed=SUMMONER_LINK_RSP");
    if let Ok(rsp) = env::var("SUMMONER_LINK_RSP") {
        println!("cargo:rerun-if-changed={rsp}");
        println!("cargo:rustc-link-arg-bins=@{rsp}");
    }
    if let Ok(map) = env::var("SUMMONER_MAP") {
        println!("cargo:rustc-link-arg-bins=-Wl,-Map={map}");
    }
}
