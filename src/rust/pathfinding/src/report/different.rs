//! The settings that differ from the defaults, from the settings' one table (settings/table.rs). A value is printed only when it is one the setting
//! can have, so that nothing else a player wrote into the file gets into the report. Key bindings and mods are counted, not listed.
use super::path_in;
use crate::settings::game_page_model::dotted;
use crate::settings::ini::{key, Ini, Key};
use crate::settings::table::{self as t, Kind, Setting};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

const NOT_SET: &str = "\u{1}";

/// None: the value is the default, or none is set. Err: a value the setting cannot have.
fn differs(s: &Setting, v: &[u8]) -> Option<Result<String, ()>> {
    if v == NOT_SET.as_bytes() || same(s, v) {
        return None;
    }
    // a card's name is free text: only a name of a card that is here is printed
    let known = !matches!(s.kind, Kind::Card) || crate::graphics_cards::names().iter().any(|n| crate::graphics_cards::same(n, &String::from_utf8_lossy(v)));
    // the game reads a number up to the first other sign, so "60 Jane" is valid
    let numbers = matches!(s.kind, Kind::Numbers(_) | Kind::Int { .. } | Kind::Real { .. } | Kind::Positive { .. } | Kind::Size);
    let plain = !numbers || v.iter().all(|c| c.is_ascii_digit() || b" .-+".contains(c)) || s.rows().iter().any(|r| r.0.as_bytes() == v);
    Some(if known && plain && s.valid(v) && v.len() <= 64 { Ok(String::from_utf8_lossy(v).into_owned()) } else { Err(()) })
}

fn same(s: &Setting, v: &[u8]) -> bool {
    let d = s.def.as_bytes();
    let number = |v: &[u8]| !v.is_empty() && v.iter().all(|c| c.is_ascii_digit() || b".-+".contains(c));
    v.eq_ignore_ascii_case(d) || (number(v) && number(d) && crate::settings::ini::atof(v) == crate::settings::ini::atof(d))
}

/// How the report names a setting: as in the ini, or by its name for one of summoner.cfg.
fn title(s: &Setting) -> String {
    if s.is_ini() { dotted(s) } else { format!("Game options, {}", if s.name.is_empty() { "another" } else { s.name }) }
}

/// Lines with a value in a section of the ini.
fn count(ini: &Ini, section: &core::ffi::CStr) -> usize {
    ini.section(section).split(|&c| c == 0).filter(|l| !l.is_empty() && l[0] != b';' && l.contains(&b'=')).count()
}

pub fn list(folder: &[u8], ini: &Ini) -> Vec<String> {
    static ACTIVE: Key = key!("Mods", "Active");
    let mut out = Vec::new();
    if !ini.exists() {
        out.push("There is no summonerfix.ini.".into());
    }
    let cfg = super::child::read(&path_in(folder, b"summoner.cfg"), t::CFG_SIZE);
    let cfg: Option<[u8; t::CFG_SIZE]> = cfg.and_then(|c| c.try_into().ok());
    for s in t::all() {
        let v = if s.is_ini() { ini.str(s.key(), NOT_SET, 300) } else { cfg.as_ref().and_then(|c| t::cfg_text(s, c)).unwrap_or_else(|| NOT_SET.into()) };
        match differs(s, &v) {
            None => {}
            Some(Ok(v)) => out.push(format!("{} = {v} (default {})", title(s), if s.def.is_empty() { "empty" } else { s.def })),
            Some(Err(())) => out.push(format!("{} = a value this setting cannot have", title(s))),
        }
    }
    for (what, section) in [("own key bindings", c"KeyBindings"), ("console commands on keys", c"ConsoleKeys")] {
        let n = count(ini, section);
        if n > 0 {
            out.push(format!("{what}: {n}"));
        }
    }
    let mods = ini.str(&ACTIVE, "", 4096).split(|&c| c == b'|').filter(|m| !m.is_empty()).count();
    if mods > 0 {
        out.push(format!("mods chosen: {mods}"));
    }
    if out.is_empty() {
        out.push("None.".into());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        let cap = &t::FRAME_CAP;
        assert_eq!(differs(cap, NOT_SET.as_bytes()), None);
        assert_eq!((differs(cap, b"0"), differs(cap, b"+0.0")), (None, None));
        assert_eq!(differs(cap, b"60"), Some(Ok("60".into())));
        assert_eq!((differs(cap, b"60 Jane"), differs(cap, b"9999")), (Some(Err(())), Some(Err(()))));
        assert_eq!((differs(&t::RENDERER, b"opengl"), differs(&t::RENDERER, b"vulkan"), differs(&t::RENDERER, b"Jane")),
                   (None, Some(Ok("vulkan".into())), Some(Err(()))));
        // the card's name is not one of a card in this computer (the tests have none)
        assert_eq!((differs(&t::GRAPHICS_CARD, b"automatic"), differs(&t::GRAPHICS_CARD, b"Jane's card")), (None, Some(Err(()))));
        // no setting of the game's defaults differs from itself
        for s in t::all() {
            assert_eq!(differs(s, s.def.as_bytes()), None);
        }
    }

    #[test]
    fn a_file() {
        let dir = std::env::temp_dir().join(std::format!("summoner-report-settings-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let folder = std::format!("{}\\", dir.display()).into_bytes();
        let ini = Ini::new();
        ini.set_path(&[&folder[..], b"summonerfix.ini"].concat());
        assert_eq!(list(&folder, &ini), ["There is no summonerfix.ini."]);
        std::fs::write(dir.join("summonerfix.ini"), "[Display]\r\nRenderer=Vulkan\r\nMode=C:\\People\\Jane\r\n[KeyBindings]\r\nA=B\r\n;C=D\r\n[Mods]\r\nEnabled=1\r\nActive=Jane's mod|two\r\n\
            [Registry]\r\nInstallPath=C:\\People\\Jane\r\n").unwrap();
        // the volume at offset 4: a half
        let cfg = |s: &Setting| matches!(s.store, t::Store::Cfg(..));
        let mut c = [0u8; t::CFG_SIZE];
        for s in t::all().filter(|s| cfg(s)) {
            assert!(t::cfg_put(s, &mut c, s.def.as_bytes()));
        }
        assert!(t::cfg_put(&t::MUSIC_VOLUME, &mut c, b"0.5"));
        std::fs::write(dir.join("summoner.cfg"), c).unwrap();
        let l = list(&folder, &ini);
        assert!(l.contains(&"Game options, Music volume = 0.5 (default 1)".into()), "{l:?}");
        std::fs::remove_file(dir.join("summoner.cfg")).unwrap();
        let l = list(&folder, &ini);
        assert_eq!(l, ["Display.Renderer = Vulkan (default OpenGL)", "Display.Mode = a value this setting cannot have", "Mods.Enabled = 1 (default 0)", "own key bindings: 1", "mods chosen: 2"]);
        std::fs::remove_file(dir.join("summonerfix.ini")).unwrap();
        std::fs::remove_dir(&dir).unwrap();
    }
}
