//! mod.txt: `name = ...`, `author = ...`, `version = ...`, `text = ...` (more than one line of text is allowed). All of it is only shown; nothing in it
//! names a file. A file that makes no sense gives no error, only less to show.
use alloc::string::String;
use alloc::vec::Vec;

/// Longer files are no mod.txt.
pub const MAX_FILE: usize = 16 * 1024;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Info {
    pub name: String,
    pub author: String,
    pub version: String,
    pub text: String,
}

/// Notepad's files: UTF-8 with or without its mark, UTF-16 with it, else the letters of Western Windows.
fn decode(b: &[u8]) -> String {
    let wide = |b: &[u8], word: fn([u8; 2]) -> u16| -> String {
        let w: Vec<u16> = b.chunks_exact(2).map(|p| word([p[0], p[1]])).collect();
        String::from_utf16_lossy(&w)
    };
    match b {
        [0xff, 0xfe, r @ ..] => wide(r, u16::from_le_bytes),
        [0xfe, 0xff, r @ ..] => wide(r, u16::from_be_bytes),
        _ => {
            let r = b.strip_prefix(b"\xef\xbb\xbf").unwrap_or(b);
            core::str::from_utf8(r).map_or_else(|_| r.iter().map(|&c| c as char).collect(), String::from)
        }
    }
}

/// The value without control characters and outer blanks, cut to `max` letters.
fn clean(s: &str, max: usize) -> String {
    let s: String = s.chars().map(|c| if c == '\t' { ' ' } else { c }).filter(|c| !c.is_control()).collect();
    let cut: String = s.trim().chars().take(max).collect();
    cut.trim_end().into()
}

pub fn read(file: &[u8]) -> Info {
    let mut i = Info::default();
    for line in decode(&file[..file.len().min(MAX_FILE)]).lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        let is = |s: &str| key.trim().eq_ignore_ascii_case(s);
        if is("name") {
            i.name = clean(value, 60);
        } else if is("author") {
            i.author = clean(value, 60);
        } else if is("version") {
            i.version = clean(value, 20);
        } else if is("text") {
            if !i.text.is_empty() {
                i.text.push(' ');
            }
            i.text.push_str(&clean(value, 600));
            i.text = clean(&i.text, 600);
        }
    }
    i
}

/// The file for a mod.txt with these values.
pub fn write(i: &Info) -> String {
    let mut s = String::new();
    for (key, v, max) in [("name", &i.name, 60), ("author", &i.author, 60), ("version", &i.version, 20), ("text", &i.text, 600)] {
        let v = clean(v, max);
        if !v.is_empty() {
            s.push_str(&alloc::format!("{key} = {v}\r\n"));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        let i = read(b"\xef\xbb\xbfName = Big = Swords \r\nAUTHOR=me\nnonsense\n version = 1.2\ntext = First\tline.\r\ntext = Second.\ncolour = red");
        assert_eq!((i.name.as_str(), i.author.as_str(), i.version.as_str(), i.text.as_str()), ("Big = Swords", "me", "1.2", "First line. Second."));
        assert_eq!(read(write(&i).as_bytes()), i);
        assert_eq!(read(b""), Info::default());
        assert_eq!(write(&Info { name: "a\nauthor = b".into(), ..Info::default() }), "name = aauthor = b\r\n");
    }

    #[test]
    fn letters() {
        assert_eq!(read("name = Schl\u{fc}ssel".as_bytes()).name, "Schl\u{fc}ssel");
        assert_eq!(read(b"name = Schl\xfcssel").name, "Schl\u{fc}ssel");
        let mut wide: Vec<u8> = vec![0xff, 0xfe];
        wide.extend("name = \u{436}\r\n".encode_utf16().flat_map(u16::to_le_bytes));
        wide.push(7);
        assert_eq!(read(&wide).name, "\u{436}");
        assert_eq!(read(b"name = a\0\x07b").name, "ab");
        assert_eq!(read(&[&b"name = "[..], &[b'x'; 500]].concat()).name.len(), 60);
        // any bytes at all
        let mut seed = 7u32;
        for _ in 0..2000 {
            let b: Vec<u8> = (0..200).map(|_| { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed >> 24) as u8 }).collect();
            read(&[b"text = ", &b[..], b"\nname = ", &b[..]].concat());
        }
    }
}
