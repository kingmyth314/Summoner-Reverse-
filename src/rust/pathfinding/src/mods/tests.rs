//! The mods folder on a real disk, in a folder of the test's own; every file is deleted by name.
extern crate std;
use super::archive::tests::make;
use super::disk::{read_mod, Place, Shelf};
use super::info::Info;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};
use std::fs;
use std::path::PathBuf;

struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("summoner-mods-test-{}-{name}", std::process::id()));
        fs::create_dir_all(d.join("mods")).unwrap();
        Dir(d)
    }
    fn put(&self, rel: &str, b: &[u8]) {
        let p = self.0.join("mods").join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, b).unwrap();
    }
    fn root(&self) -> Vec<u8> {
        format!("{}\\", self.0.display()).into_bytes()
    }
    fn fault(&self, m: &str) -> String {
        read_mod(&self.root(), m).fault.unwrap_or_default()
    }
}
/// Files one by one, then the empty folders; nothing by pattern, no link followed.
fn clear(d: &std::path::Path) {
    for e in fs::read_dir(d).unwrap().flatten() {
        if e.file_type().unwrap().is_dir() { clear(&e.path()) } else { fs::remove_file(e.path()).unwrap() }
    }
    fs::remove_dir(d).unwrap();
}
impl Drop for Dir {
    fn drop(&mut self) {
        clear(&self.0);
    }
}

#[test]
fn a_mod() {
    let d = Dir::new("a");
    d.put("swords/mod.txt", b"name = Big Swords\nauthor = me");
    d.put("swords/a.vpp", &make(&[("Items.tbl", b"packed a"), ("x.tga", b"1"), ("intro.bik", b"m"), ("run.bat", b"")]));
    d.put("swords/B.vpp", &make(&[("items.tbl", b"packed b")]));
    d.put("swords/data/tables/ITEMS.tbl", b"loose");
    d.put("swords/data/x/y.wav", b"w");
    d.put("swords/readme.md", b"");
    let m = read_mod(&d.root(), "swords");
    assert_eq!((m.fault.as_deref(), m.info.name.as_str(), m.archives.len()), (None, "Big Swords", 2));
    let names: Vec<_> = m.files.iter().map(|f| core::str::from_utf8(&f.0).unwrap()).collect();
    assert_eq!(names, ["items.tbl", "x.tga", "items.tbl", "items.tbl", "y.wav"]);
    assert!(matches!(&m.files[2].1, Place::Packed { archive: 1, .. }));
    assert!(matches!(&m.files[3].1, Place::Loose(p) if p.ends_with(b"mods\\swords\\data\\tables\\ITEMS.tbl\0")));
    assert_eq!(m.notes, ["intro.bik is in a.vpp. The game plays a movie only as a file of its own.", "2 other files are not for the game."]);
    let mark = m.mark;
    assert_eq!(read_mod(&d.root(), "swords").mark, mark);
    d.put("swords/data/x/y.wav", b"ww");
    assert_ne!(read_mod(&d.root(), "swords").mark, mark);
    d.put("swords/data/z/items.tbl", b"again");
    assert!(read_mod(&d.root(), "swords").notes[1].contains("have the same name. The game uses data\\z\\items.tbl"));
}

#[test]
fn broken_mods() {
    let d = Dir::new("b");
    let good = make(&[("a.tbl", &[1; 3000]), ("b.tbl", b"two")]);
    d.put("cut/a.vpp", &good[..good.len() - 100]);
    d.put("header/a.vpp", &[&b"RIFF"[..], &good[4..]].concat());
    let mut past = good.clone();
    past[0x800 + 64 + 60..0x800 + 64 + 64].copy_from_slice(&999_999u32.to_le_bytes());
    d.put("past/a.vpp", &past);
    let mut out = good.clone();
    out[0x800..0x800 + 12].copy_from_slice(b"..\\..\\x.tbl\0");
    d.put("out/a.vpp", &out);
    fs::create_dir_all(d.0.join("mods/empty")).unwrap();
    d.put("other/readme.txt", b"hello");
    d.put("zero/a.tbl", b"");
    d.put("odd/caf\u{e9}.tbl", b"x");
    d.put("plus/a+b.wav", b"x");
    d.put("sub/caf\u{e9}/a.tbl", b"x");
    d.put("deep/1/2/3/4/5/6/7/8/9/a.tbl", b"x");
    d.put("file", b"x");
    d.put(&format!("long/{0}/{0}/{0}/{0}/{0}/a.tbl", "a234567890123456789012345678901234567890"), b"x");
    for (m, says) in [("cut", "a.vpp: it is cut off."), ("header", "wrong header"), ("past", "b.tbl goes past its end"), ("out", "\"..\\..\\x.tbl\" in it is not allowed"),
                      ("empty", "no file in it"), ("other", "no file in it"), ("zero", "a.tbl is empty"), ("odd", "letters that are not allowed"),
                      ("plus", "letters that are not allowed"), ("sub", "letters that are not allowed"), ("deep", "too many folders"), ("file", "A mod is a folder"),
                      ("long", "too long for the game"), ("gone", "not there any more"), ("..", "The folder's name"), ("a\\..\\cut", "The folder's name"), ("nul", "The folder's name")] {
        assert!(d.fault(m).contains(says), "{m}: {:?}", d.fault(m));
        assert!(read_mod(&d.root(), m).files.is_empty());
    }
    // open in another program, without sharing
    use std::os::windows::fs::OpenOptionsExt;
    d.put("locked/a.tbl", b"x");
    d.put("locked2/a.vpp", &good);
    let hold: Vec<_> = ["locked/a.tbl", "locked2/a.vpp"].iter().map(|f| fs::OpenOptions::new().read(true).share_mode(0).open(d.0.join("mods").join(f)).unwrap()).collect();
    assert!(d.fault("locked").contains("a.tbl cannot be read: another program") && d.fault("locked2").contains("a.vpp cannot be read"));
    drop(hold);
    assert_eq!((d.fault("locked"), d.fault("locked2")), (String::new(), String::new()));
}

/// A junction needs no rights: made by cmd's mklink.
#[test]
fn links() {
    let d = Dir::new("l");
    d.put("real/a.tbl", b"x");
    d.put("host/b.tbl", b"x");
    let link = |at: &str| {
        let ok = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(d.0.join("mods").join(at)).arg(d.0.join("mods").join("real")).output().unwrap();
        assert!(ok.status.success());
    };
    link("linked");
    link("host\\inside");
    let got = (d.fault("linked"), d.fault("host"), Shelf::at(&d.root()).place("linked", "a.tbl").is_err());
    fs::remove_dir(d.0.join("mods/linked")).unwrap();
    fs::remove_dir(d.0.join("mods/host/inside")).unwrap();
    assert!(got.0.contains("link to another place") && got.1.contains("inside is a link") && got.2, "{got:?}");
    assert_eq!(d.fault("host"), "");
}

#[test]
fn the_shelf() {
    let d = Dir::new("s");
    d.put("one/x.tbl", b"1");
    d.put("Two/x.tbl", b"2");
    d.put("two/only.tbl", b"2");
    d.put("bad/a.vpp", b"no");
    fs::write(d.0.join("summonerfix.ini"), "[Display]\r\nMode=Window\r\n").unwrap();
    let s = Shelf::at(&d.root());
    let list = || s.list().iter().map(|e| format!("{}{}{}", e.folder, if e.on { "+" } else { "" }, if e.fault.is_some() { "!" } else { "" })).collect::<Vec<_>>().join(" ");
    assert_eq!((s.enabled(), list().as_str()), (false, "bad! one Two"));
    s.enable(true).unwrap();
    for m in ["Two", "bad", "one", "missing"] {
        s.set_on(m, true).unwrap();
    }
    assert!(s.set_on("../x", true).is_err());
    assert_eq!((s.enabled(), list().as_str()), (true, "Two+ bad+! one+ missing+!"));
    let c = s.conflicts();
    assert_eq!((c.len(), c[0].file.as_str(), c[0].mods.clone()), (1, "x.tbl", vec!["Two".to_string(), "one".to_string()]));
    assert!(s.move_by("two", 9).unwrap() && !s.move_by("two", 1).unwrap());
    assert_eq!(s.conflicts()[0].mods, ["one", "Two"]);
    s.set_on("bad", false).unwrap();
    s.set_on("missing", false).unwrap();
    assert_eq!(fs::read_to_string(d.0.join("summonerfix.ini")).unwrap(), "[Display]\r\nMode=Window\r\n[Mods]\r\nEnabled=1\r\nActive=one|Two\r\n");

    // a mod of the script editor's
    let i = Info { name: "My mod".into(), ..Info::default() };
    s.create("mine", &i).unwrap();
    assert!(s.create("mine", &i).unwrap_err().contains("There is a mod") && s.create("..", &i).is_err());
    let p = s.place("mine", "lenele1a.tbl").unwrap();
    assert!(p.ends_with(b"\\mods\\mine\\lenele1a.tbl"));
    fs::write(core::str::from_utf8(&p).unwrap(), "x").unwrap();
    assert_eq!(read_mod(&d.root(), "mine").info.name, "My mod");
    d.put("mine/data/level.tbl", b"x");
    assert!(s.place("mine", "Level.tbl").unwrap().ends_with(b"mine\\data\\level.tbl"));
    for f in ["..\\x.tbl", "x.exe", "a/b.tbl", "nul.tbl", ""] {
        assert!(s.place("mine", f).is_err(), "{f}");
    }
    assert!(s.place("bad", "x.tbl").is_err() && s.place("nobody", "x.tbl").is_err() && s.place("..", "x.tbl").is_err());
}
