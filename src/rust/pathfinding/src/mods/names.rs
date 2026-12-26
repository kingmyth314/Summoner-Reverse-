//! Which names a mod may use, and which files of it the game can use. A file of a mod is found by its name alone, as the game finds a file in
//! its archives; no name from an archive ever becomes a path. Names from the disk do, so they are held to the same plain letters.

pub const FOLDER_MAX: usize = 40;
/// An archive has 60 bytes for a name, the closing zero included.
pub const FILE_MAX: usize = 59;

pub const BAD_FOLDER: &str = "The folder's name may have letters, digits, spaces and _ - . ( ) ' & , ! only, 40 at most.";

/// What Windows takes for a device whatever the ending ("nul.tbl").
fn device(name: &[u8]) -> bool {
    let stem = name.split(|&c| c == b'.').next().unwrap_or(b"");
    let stem = stem.strip_suffix(b" ").unwrap_or(stem);
    let is = |s: &[u8]| stem.eq_ignore_ascii_case(s);
    is(b"con") || is(b"prn") || is(b"aux") || is(b"nul")
        || (stem.len() == 4 && stem[3].is_ascii_digit() && (stem[..3].eq_ignore_ascii_case(b"com") || stem[..3].eq_ignore_ascii_case(b"lpt")))
}

/// A name that is only a name: no folder, no drive, no device, nothing Windows would change. '+' is out because the game's sound loader (mmio)
/// reads it as a file inside a file; '|' and ';' because summonerfix.ini holds the list of mods.
fn plain(name: &[u8], max: usize) -> bool {
    !name.is_empty() && name.len() <= max
        && name.iter().all(|&c| c.is_ascii_alphanumeric() || b" _-.()'&,!".contains(&c))
        && !matches!(name[0], b' ' | b'.')
        && !matches!(name[name.len() - 1], b' ' | b'.')
        && !device(name)
}

pub fn folder_ok(name: &[u8]) -> bool {
    plain(name, FOLDER_MAX)
}

pub fn file_ok(name: &[u8]) -> bool {
    plain(name, FILE_MAX)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// A file the game reads from its data.
    Data,
    /// The same, but only as a file of its own: a movie is not read out of an archive.
    Movie,
    Archive,
    /// Not for the game: a readme, a picture of the mod, a program. Never opened.
    Other,
}

/// The endings of the game's data files (its search paths, main_loop.rs setup_data_paths, and what its archives hold). Not the player's own
/// files (.sav, .cfg, .plr), nothing that is a program or a script of Windows.
const DATA: [&[u8]; 24] = [
    b".tbl", b".tga", b".vbm", b".m2v", b".vaf", b".vf", b".wav", b".mvf", b".svf", b".vim", b".v3d", b".s3d", b".vlm", b".vfx", b".rfx", b".csc", b".pfg",
    b".vis", b".lcf", b".lkf", b".eax", b".arr", b".scr", b".ui",
];

/// The ending with its dot, "" without one.
pub fn ending(name: &[u8]) -> &[u8] {
    name.iter().rposition(|&c| c == b'.').map_or(b"", |i| &name[i..])
}

pub fn kind(name: &[u8]) -> Kind {
    let e = ending(name);
    if DATA.iter().any(|d| e.eq_ignore_ascii_case(d)) {
        Kind::Data
    } else if e.eq_ignore_ascii_case(b".bik") {
        Kind::Movie
    } else if e.eq_ignore_ascii_case(b".vpp") {
        Kind::Archive
    } else {
        Kind::Other
    }
}

/// The name after the last folder, as the game's archives look a file up.
pub fn base(path: &[u8]) -> &[u8] {
    path.iter().rposition(|&c| c == b'\\' || c == b'/').map_or(path, |i| &path[i + 1..])
}

/// Is the word `-nomods` on the command line (after the program's name)?
pub fn switched_off(line: &[u8]) -> bool {
    line.split(|c| c.is_ascii_whitespace()).any(|w| w.eq_ignore_ascii_case(b"-nomods"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        for n in ["a", "Big Swords 2.0", "o'neil & co (v1), new!", "x_y-z", "console", "com", "com10", "nully.tbl"] {
            assert!(folder_ok(n.as_bytes()) && file_ok(n.as_bytes()), "{n}");
        }
        for n in ["", ".", "..", "..\\x", "../x", "a\\b", "a/b", "c:x", "C:\\x", "\\\\host\\x", "nul", "NUL.tbl", "nul .tbl", "Con", "aux.a.b", "com1", "LPT9.wav", "x.", "x ", " x",
                  ".x", "a|b", "a;b", "a+b", "a\"b", "a*", "a?", "a<b", "a\tb", "a\nb", "a\0b", "caf\u{e9}", "a%b", "a=b"] {
            assert!(!folder_ok(n.as_bytes()) && !file_ok(n.as_bytes()), "{n:?}");
        }
        assert!(folder_ok(&[b'a'; 40]) && !folder_ok(&[b'a'; 41]) && file_ok(&[b'a'; 59]) && !file_ok(&[b'a'; 60]));
    }

    #[test]
    fn kinds() {
        let k = |n: &str| kind(n.as_bytes());
        assert_eq!([k("items.tbl"), k("A.B.TGA"), k("intro.bik"), k("m.VPP")], [Kind::Data, Kind::Data, Kind::Movie, Kind::Archive]);
        for n in ["x.exe", "x.dll", "x.bat", "x.sav", "summoner.cfg", "x.plr", "tbl", "mod.txt", "x.tbl.lnk", "", "x."] {
            assert_eq!(k(n), Kind::Other, "{n}");
        }
        assert_eq!((base(b"data\\a/b.tbl"), base(b"b.tbl"), base(b"b\\")), (&b"b.tbl"[..], &b"b.tbl"[..], &b""[..]));
    }

    #[test]
    fn command_line() {
        assert!(switched_off(b"-nomods") && switched_off(b"-window  -NoMods ") && !switched_off(b"") && !switched_off(b"-nomodsx nomods"));
    }
}
