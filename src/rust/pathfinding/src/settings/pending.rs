//! [Pending] in summonerfix.ini: display settings that were saved but not yet seen working, with their old values (r19-settings.md section 3).
//! Save writes the new values and this section; the next start counts itself in `Tried` and asks "Keep these settings?" in the main menu. Yes
//! removes the section. No, no answer, or a start that finds the section tried once already (the last one crashed, hung or was closed
//! without an answer) puts the old values back.
use super::game_page_model::{dotted, Change};
use super::ini::{atoi, Ini};
use super::table::{self as t, Setting};
use alloc::vec::Vec;
use core::ffi::CStr;

const SECTION: &CStr = c"Pending";
const TRIED: &[u8] = b"Tried";
/// The old value of a key the file did not have.
const NOT_SET: &[u8] = b"(not set)";
/// Never a value of the file: tells "not there" from "empty".
const ABSENT: &str = "\u{1}";

#[derive(Default, Debug, PartialEq)]
pub struct Pending {
    tried: i32,
    /// "Section.Key" and what stood there (None: no such line).
    old: Vec<(Vec<u8>, Option<Vec<u8>>)>,
}

impl Pending {
    fn parse(section: &[u8]) -> Pending {
        let mut p = Pending::default();
        for l in section.split(|&c| c == 0).take_while(|l| !l.is_empty()) {
            let Some(eq) = l.iter().position(|&c| c == b'=') else { continue };
            let (k, v) = (&l[..eq], &l[eq + 1..]);
            if k.eq_ignore_ascii_case(TRIED) {
                p.tried = atoi(v);
            } else if k[0..1] != b";"[..] {
                p.old.push((k.to_vec(), (v != NOT_SET).then(|| v.to_vec())));
            }
        }
        p
    }

    fn text(&self) -> Vec<u8> {
        let mut v = [TRIED, b"=", if self.tried == 0 { b"0" } else { b"1" }, b"\0"].concat();
        for (k, o) in &self.old {
            v.extend_from_slice(&[&k[..], b"=", o.as_deref().unwrap_or(NOT_SET), b"\0"].concat());
        }
        v
    }

    fn read(ini: &Ini) -> Pending {
        Pending::parse(&ini.section(SECTION))
    }
}

fn setting(name: &[u8]) -> Option<&'static Setting> {
    t::all().filter(|s| s.is_ini()).find(|s| dotted(s).as_bytes().eq_ignore_ascii_case(name))
}

/// Before the new values are written: remembers what the file has now. An older question that was never asked keeps its old values, for those
/// were the last seen working.
pub fn record(ini: &Ini, changes: &[Change]) -> Result<(), u32> {
    let mut p = Pending::read(ini);
    p.tried = 0;
    for c in changes {
        let name = dotted(c.set).into_bytes();
        match p.old.iter().position(|o| o.0.eq_ignore_ascii_case(&name)) {
            // back at what worked: nothing to ask about this one
            Some(i) if p.old[i].1.as_deref().unwrap_or(c.set.def.as_bytes()).eq_ignore_ascii_case(&c.new) => drop(p.old.remove(i)),
            Some(_) => {}
            None => {
                let now = ini.str(c.set.key(), ABSENT, 64);
                p.old.push((name, (now != ABSENT.as_bytes()).then_some(now)));
            }
        }
    }
    if p.old.is_empty() { ini.remove_section(SECTION) } else { ini.set_section(SECTION, &p.text()) }
}

/// These settings are settled now: no question about them after the next start.
pub fn forget(ini: &Ini, changes: &[Change]) -> Result<(), u32> {
    let mut p = Pending::read(ini);
    let n = p.old.len();
    p.old.retain(|o| !changes.iter().any(|c| o.0.eq_ignore_ascii_case(dotted(c.set).as_bytes())));
    match p.old.len() {
        m if m == n => Ok(()),
        0 => ini.remove_section(SECTION),
        _ => ini.set_section(SECTION, &p.text()),
    }
}

/// Is there a question? (The game calls this once at every start, before it reads any setting.)
pub fn waiting(ini: &Ini) -> bool {
    !Pending::read(ini).old.is_empty()
}

/// A start with a question waiting. True: ask it in the main menu. False: the old values are back in the file, for the last start ended without an answer.
pub fn start(ini: &Ini) -> bool {
    let mut p = Pending::read(ini);
    if p.tried != 0 {
        let _ = put_back(ini);
        return false;
    }
    p.tried = 1;
    // a file that cannot be written cannot count: ask, but nothing would stop a third try
    let _ = ini.set_section(SECTION, &p.text());
    true
}

/// Yes.
pub fn keep(ini: &Ini) -> Result<(), u32> {
    ini.remove_section(SECTION)
}

/// No, or no answer.
pub fn put_back(ini: &Ini) -> Result<(), u32> {
    for (k, v) in Pending::read(ini).old {
        if let Some(s) = setting(&k) {
            match v {
                Some(v) => ini.set(s.key(), &v)?,
                None => ini.remove(s.key())?,
            }
        }
    }
    ini.remove_section(SECTION)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, text: &str) -> (Ini, std::path::PathBuf) {
        let p = std::env::temp_dir().join(format!("summoner-pending-{}-{name}.ini", std::process::id()));
        std::fs::write(&p, text).unwrap();
        let ini = Ini::new();
        ini.set_path(p.to_str().unwrap().as_bytes());
        (ini, p)
    }
    fn change(set: &'static Setting, new: &str) -> Change {
        Change { set, old: Vec::new(), new: new.into() }
    }
    /// What Save does: the old values into [Pending], then the new ones.
    fn save(ini: &Ini, c: &[Change]) {
        record(ini, c).unwrap();
        c.iter().for_each(|c| ini.set(c.set.key(), &c.new).unwrap());
    }

    const START: &str = "[Display]\r\nRenderer=OpenGL\r\nMode=Window\r\n[Game]\r\nSpeedKey=F9\r\n";

    #[test]
    fn yes_keeps_the_new_values() {
        let (ini, p) = file("yes", START);
        assert!(!waiting(&ini));
        save(&ini, &[change(&t::RENDERER, "Vulkan"), change(&t::ANTIALIASING, "4")]);
        assert!(waiting(&ini));
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(text.contains("[Pending]\r\nTried=0\r\nDisplay.Renderer=OpenGL\r\nDisplay.Antialiasing=(not set)\r\n"), "{text}");
        assert!(start(&ini) && waiting(&ini));
        keep(&ini).unwrap();
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(!text.contains("Pending") && text.contains("Renderer=Vulkan") && text.contains("Antialiasing=4"), "{text}");
        std::fs::remove_file(&p).unwrap();
    }

    #[test]
    fn no_answer_puts_the_old_ones_back_at_the_second_start() {
        let (ini, p) = file("crash", START);
        save(&ini, &[change(&t::RENDERER, "Vulkan"), change(&t::ANTIALIASING, "4")]);
        assert!(start(&ini)); // and the game never gets to the question
        assert!(!start(&ini) && !waiting(&ini));
        assert_eq!(std::fs::read_to_string(&p).unwrap(), START);
        std::fs::remove_file(&p).unwrap();
    }

    #[test]
    fn saved_twice_before_the_restart() {
        let (ini, p) = file("twice", START);
        save(&ini, &[change(&t::RENDERER, "Vulkan")]);
        save(&ini, &[change(&t::MODE, "Exclusive")]);
        save(&ini, &[change(&t::MODE, "Fullscreen")]);
        put_back(&ini).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), START);
        save(&ini, &[change(&t::RENDERER, "Vulkan")]);
        save(&ini, &[change(&t::RENDERER, "OpenGL")]); // changed their mind: no question left
        assert!(!waiting(&ini));
        assert_eq!(std::fs::read_to_string(&p).unwrap(), START);
        // a start that was tried, then new changes: they get their own try
        save(&ini, &[change(&t::RENDERER, "Vulkan")]);
        assert!(start(&ini));
        save(&ini, &[change(&t::ANTIALIASING, "2")]);
        assert!(start(&ini));
        put_back(&ini).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), START);
        std::fs::remove_file(&p).unwrap();
    }
}
