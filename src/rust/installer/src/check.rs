//! Is this folder a complete copy of Summoner? The new game needs the eleven archives; the original program is asked for because this is an
//! addition to a player's own copy.
use std::{fs, io::Read, path::{Path, PathBuf}};

pub const ORIGINAL: &str = "Sum.exe";
pub const ARCHIVES: [&str; 11] = ["tables.vpp", "summoner.vpp", "chars.vpp", "items.vpp", "effects.vpp", "music.vpp", "sounds.vpp", "cutscene.vpp",
    "levelm.vpp", "levele.vpp", "levelt.vpp"];
/// SHA-256 of the archive of tables in the copy this game was tested with (v1.40, English, as Steam sells it; 2027-01-01).
const TESTED_TABLES: &str = "3eb4902c34a919854c2e2c0b2ef6ff87af6c3180490b9dd5ad9f506a0315a4d6";

pub struct Found {
    pub dir: PathBuf,
    /// The same tables as in the tested copy. Another language or version is not refused, only mentioned.
    pub tested: bool,
}

/// An archive's header: the mark, version 1, the number of files, the archive's size. A download or copy that stopped early does not have that size.
pub fn archive_ok(head: &[u8], size: u64) -> bool {
    let w = |i: usize| head.get(i..i + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
    w(0) == Some(0x51890ace) && w(4) == Some(1) && w(12).map(u64::from) == Some(size)
}

/// A 32-bit Windows program.
pub fn program_ok(head: &[u8]) -> bool {
    let Some(at) = head.get(0x3c..0x40).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize) else { return false };
    head.starts_with(b"MZ") && at.checked_add(6).and_then(|end| head.get(at..end)) == Some(&b"PE\0\0\x4c\x01"[..])
}

fn head(p: &Path) -> Option<(Vec<u8>, u64)> {
    let f = fs::File::open(p).ok()?;
    let n = f.metadata().ok()?.len();
    let mut b = Vec::new();
    f.take(4096).read_to_end(&mut b).ok()?;
    Some((b, n))
}

/// Only whether it could be one: cheap, for the search.
pub fn looks_like(dir: &Path) -> bool {
    dir.join(ORIGINAL).is_file() && dir.join(ARCHIVES[0]).is_file()
}

pub fn look(dir: &Path) -> Result<Found, String> {
    let (mut missing, mut damaged) = (Vec::new(), Vec::new());
    match head(&dir.join(ORIGINAL)) {
        None => missing.push(ORIGINAL),
        Some((b, _)) if !program_ok(&b) => damaged.push(ORIGINAL),
        _ => {}
    }
    for a in ARCHIVES {
        match head(&dir.join(a)) {
            None => missing.push(a),
            Some((b, n)) if !archive_ok(&b, n) => damaged.push(a),
            _ => {}
        }
    }
    if missing.is_empty() && damaged.is_empty() {
        let tested = fs::read(dir.join(ARCHIVES[0])).is_ok_and(|b| crate::win::sha256_hex(&b) == TESTED_TABLES);
        return Ok(Found { dir: dir.to_path_buf(), tested });
    }
    let mut t = format!("This is not a complete copy of Summoner:\n{}\n", dir.display());
    if !missing.is_empty() {
        t += &format!("\nMissing: {}", missing.join(", "));
    }
    if !damaged.is_empty() {
        t += &format!("\nDamaged or cut short: {}", damaged.join(", "));
    }
    t += "\n\nIf you have the game from a store, let the store repair it (in Steam: Properties, Installed Files, Verify).";
    Err(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archives() {
        let mut h = Vec::new();
        for v in [0x51890aceu32, 1, 7, 2048] {
            h.extend(v.to_le_bytes());
        }
        assert!(archive_ok(&h, 2048));
        assert!(!archive_ok(&h, 2047), "cut short");
        assert!(!archive_ok(&h[..12], 2048));
        h[0] = 0;
        assert!(!archive_ok(&h, 2048));
    }
    #[test]
    fn programs() {
        let mut p = vec![0u8; 0x100];
        p[..2].copy_from_slice(b"MZ");
        p[0x3c] = 0x80;
        p[0x80..0x86].copy_from_slice(b"PE\0\0\x4c\x01");
        assert!(program_ok(&p));
        p[0x84] = 0x64;
        assert!(!program_ok(&p), "a 64-bit program is not the original");
        p[0x3c..0x40].fill(0xff);
        assert!(!program_ok(&p));
        assert!(!program_ok(b"MZ"));
    }
}
