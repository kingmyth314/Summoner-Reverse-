//! Takes the player's name, the computer's name and every path out of the report. Paths under the game's folder keep what is under it; any other
//! path is cut whole, for a folder's name can be a person's. One last gate: every line of the report goes through it, whoever wrote it.
use alloc::vec::Vec;

const GAME: &[u8] = b"<game>";
const PATH: &[u8] = b"<path>";
const NAME: &[u8] = b"<name>";

pub struct Cleaner {
    /// Without the closing backslash.
    folder: Vec<u8>,
    names: Vec<Vec<u8>>,
}

fn is_slash(c: u8) -> bool {
    c == b'\\' || c == b'/'
}
/// Part of a word: letters, digits, and every byte of another alphabet.
fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c >= 0x80
}
fn same(a: u8, b: u8) -> bool {
    a.eq_ignore_ascii_case(&b) || (is_slash(a) && is_slash(b))
}
fn starts(s: &[u8], with: &[u8]) -> bool {
    s.len() >= with.len() && s.iter().zip(with).all(|(&a, &b)| same(a, b))
}

impl Cleaner {
    pub fn new(folder: &[u8], names: &[&[u8]]) -> Cleaner {
        let folder = folder.strip_suffix(b"\\").unwrap_or(folder).to_vec();
        let mut all: Vec<Vec<u8>> = Vec::new();
        for n in names {
            let n = n.trim_ascii();
            // the whole name, then its parts ("Jane Doe": also "Doe" alone)
            for p in core::iter::once(n).chain(n.split(|c| !is_word(*c)).filter(|p| p.len() > 2)) {
                if p.len() > 1 && !all.iter().any(|a| a.eq_ignore_ascii_case(p)) {
                    all.push(p.to_vec());
                }
            }
        }
        all.sort_by_key(|n| core::cmp::Reverse(n.len())); // the longest first, or a part would be all that goes
        Cleaner { folder, names: all }
    }

    /// The names Windows knows of the player and the computer.
    pub fn of_this_computer(folder: &[u8]) -> Cleaner {
        let names = super::system::names();
        Cleaner::new(folder, &names.iter().map(|n| &n[..]).collect::<Vec<_>>())
    }

    pub fn line(&self, l: &[u8]) -> Vec<u8> {
        self.without_names(&self.without_paths(l))
    }

    fn without_paths(&self, l: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(l.len());
        let mut i = 0;
        while i < l.len() {
            let rest = &l[i..];
            let first = i == 0 || !l[i - 1].is_ascii_alphanumeric();
            let drive = first && rest.len() > 2 && rest[0].is_ascii_alphabetic() && rest[1] == b':' && is_slash(rest[2]);
            let share = rest.len() > 2 && rest[0] == b'\\' && rest[1] == b'\\' && (is_word(rest[2]) || rest[2] == b'?' || rest[2] == b'.');
            if !drive && !share {
                out.push(l[i]);
                i += 1;
                continue;
            }
            // the game's folder, and nothing that only begins like it
            let after = rest.get(self.folder.len()).copied();
            if self.folder.len() > 1 && starts(rest, &self.folder) && after.is_none_or(|c| is_slash(c) || matches!(c, b'"' | b')' | b',' | b';')) {
                out.extend_from_slice(GAME);
                i += self.folder.len();
                continue;
            }
            // where a path with blanks in it ends cannot be told: all to the closing quote or the end of the line goes
            out.extend_from_slice(PATH);
            i = rest.iter().position(|&c| c == b'"').map_or(l.len(), |n| i + n);
        }
        out
    }

    fn without_names(&self, l: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(l.len());
        let mut i = 0;
        while i < l.len() {
            let hit = (i == 0 || !is_word(l[i - 1]))
                .then(|| self.names.iter().find(|n| starts(&l[i..], n) && l.get(i + n.len()).is_none_or(|&c| !is_word(c))))
                .flatten();
            match hit {
                Some(n) => {
                    out.extend_from_slice(NAME);
                    i += n.len();
                }
                None => {
                    out.push(l[i]);
                    i += 1;
                }
            }
        }
        out
    }

    /// The file's text: every line cleaned, control characters out, Windows line ends.
    pub fn text(&self, lines: &[Vec<u8>]) -> Vec<u8> {
        let mut out = Vec::new();
        for l in lines {
            out.extend(self.line(l).iter().map(|&c| if c < b' ' { b' ' } else { c }));
            out.extend_from_slice(b"\r\n");
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use alloc::vec;

    fn c(folder: &str, names: &[&str]) -> impl Fn(&str) -> String {
        let c = Cleaner::new(folder.as_bytes(), &names.iter().map(|n| n.as_bytes()).collect::<Vec<_>>());
        move |l| String::from_utf8(c.line(l.as_bytes())).unwrap()
    }

    #[test]
    fn a_folder_with_the_players_name() {
        let f = c("C:\\People\\Jane Q Doe\\Games\\Summoner\\", &["Jane Q Doe", "JANES-PC"]);
        assert_eq!(f("reg set 'InstallPath' = sz:C:\\People\\Jane Q Doe\\Games\\Summoner"), "reg set 'InstallPath' = sz:<game>");
        assert_eq!(f("gr trace: c:/people/jane q doe/games/summoner/agent/x.txt"), "gr trace: <game>/agent/x.txt");
        assert_eq!(f("host: C:\\People\\Jane Q Doe\\Games\\Summoner\\Summoner-x64.exe, 64-bit"), "host: <game>\\Summoner-x64.exe, 64-bit");
        // not the game's folder, only like it
        assert_eq!(f("C:\\People\\Jane Q Doe\\Games\\Summoner 2\\x"), "<path>");
        assert_eq!(f("C:\\People\\Jane Q Doe\\Games\\SummonerOld\\x"), "<path>");
        // other places, whole
        assert_eq!(f("open \"D:\\Backup of Doe\\a b.txt\" failed"), "open \"<path>\" failed");
        assert_eq!(f("from \\\\JANES-PC\\share\\x and more"), "from <path>");
        assert_eq!(f("\\\\?\\C:\\People\\Jane\\x"), "<path>");
        assert_eq!(f("driver C:\\Windows\\x.dll"), "driver <path>");
    }

    #[test]
    fn names_alone() {
        let f = c("D:\\", &["Jane Doe", "bo", "J", "JANES-PC", ""]);
        assert_eq!(f("save of jane doe, DOE and Bo on janes-pc"), "save of <name>, <name> and <name> on <name>");
        assert_eq!(f("Janet bold J abode doe2"), "Janet bold J abode doe2"); // other words stay, and one letter is no name
        assert_eq!(f("D:\\Summoner\\x"), "<path>"[..0].to_owned() + "<game>\\Summoner\\x");
    }

    #[test]
    fn what_is_no_path() {
        let f = c("C:\\Games\\Summoner", &["Jane"]);
        for same in ["15:28:29.280 vulkan: GPU 0: Intel(R) Arc(TM) 140V GPU (8GB)", "http://example.org/x", "1920 x 1080, 144 Hz", "a: b", "and\\or", "C:"] {
            assert_eq!(f(same), same);
        }
    }

    #[test]
    fn the_whole_text() {
        let c = Cleaner::new(b"C:\\G", &[b"Jane"]);
        assert_eq!(c.text(&vec![b"a\tJane".to_vec(), Vec::new(), b"C:\\G\\b".to_vec()]), b"a <name>\r\n\r\n<game>\\b\r\n");
    }
}
