//! Packs the game into the installer: SUMMONER_PAYLOAD names the exe (tools/installer.mjs sets it). Without it the pack is empty, for `cargo test`.
//! The pack: the exe's size (8 bytes), its SHA-256 (32 bytes), then the exe compressed by Windows' own LZMS (cabinet.dll).
use std::{env, fs, path::Path, process::Command, ptr::null};
use windows_sys::Win32::{Security::Cryptography::*, Storage::Compression::*};

fn main() {
    for v in ["SUMMONER_PAYLOAD", "SUMMONER_VERSION"] {
        println!("cargo:rerun-if-env-changed={v}");
    }
    for f in ["build.rs", "setup.manifest", "notices.txt"] {
        println!("cargo:rerun-if-changed={f}");
    }
    let out = env::var("OUT_DIR").unwrap();
    let mut pack = Vec::new();
    if let Ok(p) = env::var("SUMMONER_PAYLOAD") {
        println!("cargo:rerun-if-changed={p}");
        let exe = fs::read(&p).expect("SUMMONER_PAYLOAD");
        let mut sha = [0u8; 32];
        let mut h = null::<u8>() as COMPRESSOR_HANDLE;
        let mut small = vec![0u8; exe.len() + 65536];
        let mut n = 0usize;
        unsafe {
            assert_eq!(BCryptHash(BCRYPT_SHA256_ALG_HANDLE, null(), 0, exe.as_ptr(), exe.len() as u32, sha.as_mut_ptr(), 32), 0);
            assert!(CreateCompressor(COMPRESS_ALGORITHM_LZMS, null(), &mut h) != 0, "CreateCompressor");
            assert!(Compress(h, exe.as_ptr().cast(), exe.len(), small.as_mut_ptr().cast(), small.len(), &mut n) != 0, "Compress");
            CloseCompressor(h);
        }
        pack.extend_from_slice(&(exe.len() as u64).to_le_bytes());
        pack.extend_from_slice(&sha);
        pack.extend_from_slice(&small[..n]);
    }
    fs::write(Path::new(&out).join("game.pack"), pack).unwrap();
    println!("cargo:rustc-env=SETUP_VERSION={}", env::var("SUMMONER_VERSION").unwrap_or("test".into()));

    // The manifest (today's dialogs, no administrator rights, sharp text) as a resource.
    let rc = Path::new(&out).join("setup.rc");
    let m = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("setup.manifest");
    fs::write(&rc, format!("1 24 \"{}\"\n", m.display().to_string().replace('\\', "/"))).unwrap();
    let o = Path::new(&out).join("setup.res.o");
    let ok = Command::new("x86_64-w64-mingw32-windres").arg(&rc).arg("-o").arg(&o).status().expect("windres (llvm-mingw's bin on PATH)").success();
    assert!(ok, "windres failed");
    println!("cargo:rustc-link-arg-bins={}", o.display());
}
