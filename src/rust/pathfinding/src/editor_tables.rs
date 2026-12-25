//! Round 17 (2026-12-25), the script editor's save bugs C221, G221 and G222 (src/rust/notes/r17-edbug1.md): the two tables that several
//! scripts share, `<level>.tbl` and `level_items.tbl`, rewritten as text. The old file is read whole and every byte that the open script
//! does not own goes into the new one; no loop waits for a line that may never come. Nothing here calls the game (unit tests below);
//! `editor_files.rs` collects the values and writes the file.

#[cfg(not(test))]
use alloc::{format, string::String, vec, vec::Vec};

/// A cursor over a table with the game's idea of white space (`TextFile`: spaces and control characters, `//` and block comments).
struct Scan<'a> {
    b: &'a [u8],
    i: usize,
}
impl<'a> Scan<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() {
            let r = &self.b[self.i..];
            if r[0] <= b' ' {
                self.i += 1;
            } else if r.starts_with(b"//") {
                self.i += r.iter().position(|&c| c == b'\r' || c == b'\n').unwrap_or(r.len());
            } else if r.starts_with(b"/*") {
                self.i += r.windows(2).skip(2).position(|w| w == b"*/").map_or(r.len(), |p| p + 4);
            } else {
                break;
            }
        }
    }
    fn accept(&mut self, s: &[u8]) -> bool {
        self.ws();
        let ok = self.b.len() - self.i >= s.len() && self.b[self.i..self.i + s.len()].eq_ignore_ascii_case(s);
        if ok {
            self.i += s.len();
        }
        ok
    }
    fn string(&mut self) -> Option<&'a [u8]> {
        self.ws();
        if self.b.get(self.i) != Some(&b'"') {
            return None;
        }
        let from = self.i + 1;
        let n = self.b[from..].iter().position(|&c| c == b'"' || c == b'\r' || c == b'\n')?;
        if self.b[from + n] != b'"' {
            return None;
        }
        self.i = from + n + 1;
        Some(&self.b[from..from + n])
    }
    /// The next word (a number).
    fn word(&mut self) -> &'a [u8] {
        self.ws();
        let from = self.i;
        while self.i < self.b.len() && self.b[self.i] > b' ' {
            self.i += 1;
        }
        &self.b[from..self.i]
    }
    fn float(&mut self) -> Option<f32> {
        core::str::from_utf8(self.word()).ok()?.parse().ok()
    }
}

/// The offset after the line that holds `i` (its line end included).
fn line_end(b: &[u8], i: usize) -> usize {
    b[i..].iter().position(|&c| c == b'\n').map_or(b.len(), |p| i + p + 1)
}
fn trimmed(l: &[u8]) -> &[u8] {
    l.trim_ascii()
}
fn is_rule(l: &[u8]) -> bool {
    trimmed(l).starts_with(b"//-")
}
/// `i`, or the offset after the blank line at `i`.
fn past_blank(b: &[u8], i: usize) -> usize {
    let e = line_end(b, i);
    if trimmed(&b[i..e]).is_empty() { e } else { i }
}
/// The text as lines without their ends (`File::write_line` adds one to each).
fn lines(b: &[u8]) -> Vec<Vec<u8>> {
    let mut v: Vec<Vec<u8>> = b.split(|&c| c == b'\n').map(|l| l.strip_suffix(b"\r").unwrap_or(l).to_vec()).collect();
    if v.last().is_some_and(|l| l.is_empty()) {
        v.pop();
    }
    v
}
fn put(out: &mut Vec<u8>, line: &[u8]) {
    if !out.is_empty() && !out.ends_with(b"\n") {
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(line);
    out.extend_from_slice(b"\r\n");
}

// ---- <level>.tbl: "#Ambient Sounds" (C221, G221) ----------------------------------------------------------------------

/// An ambient navpoint of the open script. `keep_line`: its line stays when it has no sound now (the sound did not load, or the line
/// belongs to another script and this navpoint took its name).
pub struct AmbientNav {
    pub name: Vec<u8>,
    pub pos: [f32; 3],
    pub keep_line: bool,
}
/// A sound that plays in the level now.
pub struct Ambient {
    pub pos: [f32; 3],
    pub sound: Vec<u8>,
    pub min_range: f32,
    pub volume: f32,
    pub rolloff: f32,
    pub delay_ms: i32,
    /// `"\t<sound>"...` as the editor writes it, after `$Ambient: "<name>"`.
    pub text: Vec<u8>,
}
struct AmbientLine<'a> {
    name: &'a [u8],
    sound: &'a [u8],
    v: [f32; 3],
    delay_ms: i32,
}

/// The fields of one `$Ambient:` line, as `level_parse_ambient` reads them.
fn ambient_line(l: &[u8]) -> Option<AmbientLine<'_>> {
    let mut s = Scan { b: l, i: 0 };
    if !s.accept(b"$Ambient:") {
        return None;
    }
    let (name, sound) = (s.string()?, s.string()?);
    let v = [s.float()?, s.float()?, s.float()?];
    let delay = s.float().unwrap_or(0.0);
    Some(AmbientLine { name, sound, v, delay_ms: (delay as f64 * 1000.0) as i32 })
}
/// A number for a table: one decimal as the editor has it, more only when the loader would read another number from that.
fn number(v: f32) -> String {
    (1..=6).map(|d| format!("{v:.d$}")).find(|s| s.parse() == Ok(v)).unwrap_or_else(|| format!("{v:.6}"))
}
/// The delay in seconds; the loader cuts seconds * 1000 to whole milliseconds.
fn seconds(ms: i32) -> String {
    let s = ms as f64 / 1000.0;
    let tries = (1..=3).map(|d| format!("{s:.d$}")).chain([format!("{:.4}", s + 0.0005)]);
    let read = |s: &String| s.parse::<f32>().map(|v| (v as f64 * 1000.0) as i32) == Ok(ms);
    tries.into_iter().find(read).unwrap_or_else(|| format!("{s:.3}"))
}
/// `Ambient::text`. EDITOR_FIX: (K220's neighbour) the original printed one decimal always, so a volume of 0.75 became 0.8.
pub fn ambient_text(sound: &[u8], min_range: f32, volume: f32, rolloff: f32, delay_ms: i32) -> Vec<u8> {
    let numbers = format!("\"\t{}\t{}\t{}\t{}", number(min_range), number(volume), number(rolloff), seconds(delay_ms));
    [b"\t\"", sound, numbers.as_bytes()].concat()
}
impl Ambient {
    /// The line says what plays: the values of the file survive as they are written there.
    fn is(&self, l: &AmbientLine) -> bool {
        let near = |a: f32, b: f32| (a - b).abs() <= 1e-4 * a.abs().max(1e-3);
        let min = if l.v[0] <= 0.0 { 1.0 } else { l.v[0] }; // snd_get_handle
        self.sound.eq_ignore_ascii_case(l.sound) && near(self.min_range, min) && near(self.volume, l.v[1]) && near(self.rolloff, l.v[2])
            && (self.delay_ms - l.delay_ms).abs() <= 1
    }
    fn line(&self, name: &[u8]) -> Vec<u8> {
        [b"$Ambient: \"", name, b"\"", &self.text[..]].concat()
    }
}

/// The script text has a navpoint of that name.
pub fn defines_navpoint(script: &[u8], name: &[u8]) -> bool {
    script.split(|&c| c == b'\n').any(|l| {
        let mut s = Scan { b: l, i: 0 };
        s.accept(b"$Name:") && s.string().is_some_and(|n| n.eq_ignore_ascii_case(name))
    })
}

/// The level table with the open script's ambient sounds. A line stays as it is when the open script does not define its name, or when
/// it still says what plays; a changed one is replaced in its place; new ones follow the last line. None: the table has no
/// "#Ambient Sounds" line (the caller leaves the old file alone).
pub fn rewrite_level_table(old: &[u8], navs: &[AmbientNav], sounds: &[Ambient]) -> Option<Vec<Vec<u8>>> {
    let mut i = 0;
    while !trimmed(&old[i..line_end(old, i)]).to_ascii_lowercase().starts_with(b"#ambient sounds") {
        i = line_end(old, i);
        if i >= old.len() {
            return None;
        }
    }
    let start = line_end(old, i);
    // The lines of the section: up to the next "#..." line outside a comment.
    let (mut at, mut spans, mut comment) = (start, Vec::new(), false);
    while at < old.len() {
        let e = line_end(old, at);
        let l = trimmed(&old[at..e]);
        if !comment && l.starts_with(b"#") {
            break;
        }
        spans.push((at, e, !comment));
        let mut k = 0;
        while k < l.len() {
            let r = &l[k..];
            if comment && r.starts_with(b"*/") {
                comment = false;
                k += 2;
            } else if !comment && r.starts_with(b"/*") {
                comment = true;
                k += 2;
            } else if !comment && r.starts_with(b"//") {
                break;
            } else {
                k += 1;
            }
        }
        at = e;
    }
    let end = at;

    // Which sound a line stands for: first the lines that still say what plays, then the others in order.
    let parsed: Vec<Option<AmbientLine>> = spans.iter().map(|&(a, b, live)| if live { ambient_line(&old[a..b]) } else { None }).collect();
    let nav_of = |l: &AmbientLine| navs.iter().find(|n| n.name.eq_ignore_ascii_case(l.name));
    let mut used = vec![false; sounds.len()];
    let mut take = |pos: [f32; 3], l: Option<&AmbientLine>| {
        let k = (0..sounds.len()).find(|&k| !used[k] && sounds[k].pos == pos && l.is_none_or(|l| sounds[k].is(l)))?;
        used[k] = true;
        Some(k)
    };
    #[derive(Clone, Copy, PartialEq)]
    enum To {
        Keep,
        Open,
        Drop,
        Sound(usize),
    }
    let mut to: Vec<To> = parsed.iter().map(|l| match l {
        Some(l) => match nav_of(l) {
            Some(n) if take(n.pos, Some(l)).is_none() => To::Open,
            _ => To::Keep,
        },
        None => To::Keep,
    }).collect();
    for (t, l) in to.iter_mut().zip(&parsed) {
        if *t == To::Open {
            let n = nav_of(l.as_ref()?)?;
            *t = match take(n.pos, None) {
                Some(k) => To::Sound(k),
                None if n.keep_line => To::Keep,
                None => To::Drop,
            };
        }
    }
    let mut new = Vec::new();
    for n in navs {
        while let Some(k) = take(n.pos, None) {
            new.push(sounds[k].line(&n.name));
        }
    }

    // New lines go after the last $Ambient: line, or after the section's rule and blank line.
    let place = parsed.iter().rposition(|l| l.is_some()).map(|k| k + 1).unwrap_or_else(|| {
        let mut k = 0;
        if spans.get(k).is_some_and(|&(a, b, _)| is_rule(&old[a..b])) {
            k += 1;
        }
        if spans.get(k).is_some_and(|&(a, b, _)| trimmed(&old[a..b]).is_empty()) {
            k += 1;
        }
        k
    });
    let mut out = old[..start].to_vec();
    for k in 0..=spans.len() {
        if k == place {
            for l in &new {
                put(&mut out, l);
            }
        }
        if let Some(&(a, b, _)) = spans.get(k) {
            match to[k] {
                To::Drop => {}
                To::Sound(s) => put(&mut out, &sounds[s].line(parsed[k].as_ref()?.name)),
                _ => out.extend_from_slice(&old[a..b]),
            }
        }
    }
    if !out.ends_with(b"\n") && end < old.len() {
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(&old[end..]);
    Some(lines(&out))
}

// ---- level_items.tbl (C221, G222) ---------------------------------------------------------------------------------------

/// One record of the level's section.
pub struct ItemRecord<'a> {
    pub name: &'a [u8],
    pub script: &'a [u8],
    pub item: &'a [u8],
    pub navpoint: &'a [u8],
    /// `+Event:`'s level and flag.
    pub event: Option<(&'a [u8], &'a [u8])>,
}
/// What becomes of a record of the open script.
pub enum Own {
    Keep,
    Drop,
    Write(Vec<Vec<u8>>),
}
const RULE: &[u8] = b"// -----------------------------------------------------------------------------";

/// level_items.tbl with the open script's items: `own` says what each of its records in the level's section becomes, `new` gives the ones
/// the file does not have. The records of every other script, and everything outside the section, stay as they are. None: the file has
/// neither the level's `#Level:` line nor `#End`, or a record in the section cannot be read (the caller leaves the old file alone).
pub fn rewrite_level_items(old: &[u8], level: &[u8], script: &[u8], own: &mut dyn FnMut(&ItemRecord) -> Own, new: &mut dyn FnMut() -> Vec<Vec<Vec<u8>>>) -> Option<Vec<Vec<u8>>> {
    let head = [b"#Level: \"", level, b"\""].concat();
    let mut i = 0;
    let found = loop {
        if i >= old.len() {
            return None;
        }
        let l = trimmed(&old[i..line_end(old, i)]);
        if l.starts_with(&head) {
            break true;
        }
        if l.starts_with(b"#End") {
            break false;
        }
        i = line_end(old, i);
    };
    if !found {
        let mut out = old[..i].to_vec();
        for l in [RULE, b"//", &head, b""] {
            put(&mut out, l);
        }
        for r in new() {
            r.iter().for_each(|l| put(&mut out, l));
            put(&mut out, b"");
        }
        out.extend_from_slice(&old[i..]);
        return Some(lines(&out));
    }

    let first = past_blank(old, line_end(old, i));
    let mut out = old[..first].to_vec();
    if first == line_end(old, i) {
        put(&mut out, b"");
    }
    let mut done = first; // everything before it is in `out`
    let mut s = Scan { b: old, i: first };
    loop {
        s.ws();
        let from = s.i;
        if !s.accept(b"$Name:") {
            break;
        }
        let name = s.string()?;
        let mut field = |k: &[u8]| if s.accept(k) { s.string() } else { None };
        let (rs, item, navpoint) = (field(b"$Script:")?, field(b"$Item:")?, field(b"$Navpoint:")?);
        let mut last = s.i;
        if s.accept(b"+Count:") {
            s.word();
            last = s.i;
        }
        let event = if s.accept(b"+Event:") {
            let e = (s.string()?, s.string()?);
            last = s.i;
            Some(e)
        } else {
            None
        };
        s.i = last;
        let after = past_blank(old, line_end(old, last));
        let to = if rs.eq_ignore_ascii_case(script) { own(&ItemRecord { name, script: rs, item, navpoint, event }) } else { Own::Keep };
        out.extend_from_slice(&old[done..from]); // comments between two records
        match to {
            Own::Keep => out.extend_from_slice(&old[from..after]),
            Own::Drop => {}
            Own::Write(l) => {
                l.iter().for_each(|l| put(&mut out, l));
                put(&mut out, b"");
            }
        }
        done = after;
        s.i = after;
    }
    let mut blank = true;
    for r in new() {
        if !blank {
            put(&mut out, b"");
        }
        r.iter().for_each(|l| put(&mut out, l));
        blank = false;
    }
    // a second blank line that stood after the last record closes the new one
    if !blank && past_blank(old, done) == done {
        put(&mut out, b"");
    }
    out.extend_from_slice(&old[done..]);
    Some(lines(&out))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(v: Option<Vec<Vec<u8>>>) -> String {
        v.unwrap().iter().map(|l| String::from_utf8(l.clone()).unwrap() + "\r\n").collect()
    }
    fn nav(name: &str, x: f32) -> AmbientNav {
        AmbientNav { name: name.into(), pos: [x, 0.0, 0.0], keep_line: false }
    }
    fn snd(x: f32, sound: &str, min: f32, vol: f32) -> Ambient {
        Ambient { pos: [x, 0.0, 0.0], sound: sound.into(), min_range: min, volume: vol, rolloff: 1.0, delay_ms: 0,
                  text: format!("\t\"{sound}\"\t{min:.1}\t{vol:.1}\t1.0\t0.0").into() }
    }
    const HEAD: &str = "#Effects\r\n\r\n//---\r\n#Ambient Sounds\r\n//---\r\n\r\n";
    const TAIL: &str = "\r\n//---\r\n#Triggers\r\n$Trigger: \"a\"\r\n";
    fn l(name: &str, sound: &str, min: &str, vol: &str) -> String {
        format!("$Ambient: \"{name}\"\t\"{sound}\"\t{min}\t{vol}\t1.0\t0.0\r\n")
    }

    #[test]
    fn c221_a_table_without_the_line_is_refused() {
        assert!(rewrite_level_table(b"", &[], &[]).is_none());
        assert!(rewrite_level_table(b"#Effects\r\n#Triggers\r\n", &[], &[]).is_none());
        assert!(rewrite_level_table(b"#Effects", &[], &[]).is_none());
        let mut none = || Vec::new();
        assert!(rewrite_level_items(b"", b"masad", b"masad", &mut |_| Own::Keep, &mut none).is_none());
        assert!(rewrite_level_items(b"#Level Items\r\n#Level: \"eleh\"\r\n", b"masad", b"masad", &mut |_| Own::Keep, &mut none).is_none());
        // a record cut short
        assert!(rewrite_level_items(b"#Level: \"m\"\r\n$Name: \"m-0\"\r\n#End\r\n", b"m", b"m", &mut |_| Own::Keep, &mut none).is_none());
    }
    #[test]
    fn c221_line_feeds_alone_a_long_line_and_no_triggers() {
        let long = "x".repeat(2000);
        let old = format!("//{long}\n#Ambient Sounds\n{}", l("$a", "s", "2.0", "1.0").replace("\r\n", "\n"));
        assert_eq!(text(rewrite_level_table(old.as_bytes(), &[nav("$a", 1.0)], &[snd(1.0, "s", 2.0, 1.0)])), old.replace('\n', "\r\n"));
    }
    #[test]
    fn a_given_up_name_loses_its_line() {
        let old = [HEAD, "$Ambient: \"$a\" \"s\" 2.0 1.0 1.0\r\n", "$Ambient: \"$b\" \"s\" 2.0 1.0 1.0\r\n", TAIL].concat();
        let gone = AmbientNav { name: b"$a".to_vec(), pos: [f32::NAN; 3], keep_line: false };
        assert_eq!(text(rewrite_level_table(old.as_bytes(), &[gone], &[])), [HEAD, "$Ambient: \"$b\" \"s\" 2.0 1.0 1.0\r\n", TAIL].concat());
        assert!(defines_navpoint(b"#Navpoints\r\n$Name:\t\"$Ambient001\"\r\n", b"$ambient001") && !defines_navpoint(b"$Type: \"$a\"", b"$a"));
    }
    #[test]
    fn a_typed_number_is_written_as_typed() {
        let t = |min, vol, roll, ms| String::from_utf8(ambient_text(b"a.wav", min, vol, roll, ms)).unwrap();
        assert_eq!(t(25.0, 0.75, 1.0, 0), "\t\"a.wav\"\t25.0\t0.75\t1.0\t0.0");
        assert_eq!(t(10.0, 0.8, 0.05, 2250), "\t\"a.wav\"\t10.0\t0.8\t0.05\t2.25");
        for ms in 0..20000 {
            assert_eq!((seconds(ms).parse::<f32>().unwrap() as f64 * 1000.0) as i32, ms);
        }
    }
    #[test]
    fn g221_foreign_lines_stay_as_they_are() {
        // the script defines $b only; odd spacing, a commented line and a duplicate name survive
        let a = "$ambient:  \"$a\"   \"x.wav\" 1.25 .5 1 0 // note\r\n";
        let c = "//$Ambient: \"$c\"\t\"y\"\t1.0\t1.0\t1.0\t0.0\r\n";
        let old = [HEAD, a, &l("$b", "s", "2.0", "1.0"), c, &l("$a", "z", "3.0", "1.0"), TAIL].concat();
        let same = rewrite_level_table(old.as_bytes(), &[nav("$b", 1.0)], &[snd(1.0, "s", 2.0, 1.0), snd(9.0, "x.wav", 1.25, 0.5)]);
        assert_eq!(text(same), old);
        let changed = rewrite_level_table(old.as_bytes(), &[nav("$b", 1.0)], &[snd(1.0, "t", 2.0, 1.0)]);
        assert_eq!(text(changed), old.replace(&l("$b", "s", "2.0", "1.0"), &l("$b", "t", "2.0", "1.0")));
    }
    #[test]
    fn g221_new_removed_and_failed_sounds() {
        let old = [HEAD, &l("$a", "s", "2.25", "1.0"), &l("$b", "s", "2.0", "1.0"), TAIL].concat();
        let (n, s) = ([nav("$a", 1.0), nav("$b", 2.0), nav("$new", 3.0)], [snd(3.0, "n", 1.0, 1.0), snd(1.0, "s", 2.25, 1.0)]);
        // $b has no sound any more: dropped; $a keeps its two decimals; $new comes last
        assert_eq!(text(rewrite_level_table(old.as_bytes(), &n, &s)), [HEAD, &l("$a", "s", "2.25", "1.0"), &l("$new", "n", "1.0", "1.0"), TAIL].concat());
        let keep = [AmbientNav { keep_line: true, ..nav("$b", 2.0) }];
        assert_eq!(text(rewrite_level_table(old.as_bytes(), &keep, &[])), old);
    }
    #[test]
    fn g221_two_sounds_at_one_navpoint() {
        let old = [HEAD, &l("$a", "s", "2.0", "1.0"), &l("$a", "t", "2.0", "1.0"), TAIL].concat();
        assert_eq!(text(rewrite_level_table(old.as_bytes(), &[nav("$A", 1.0)], &[snd(1.0, "t", 2.0, 1.0), snd(1.0, "u", 2.0, 1.0)])),
                   [HEAD, &l("$a", "u", "2.0", "1.0"), &l("$a", "t", "2.0", "1.0"), TAIL].concat());
    }
    #[test]
    fn g221_first_sound_of_a_table() {
        assert_eq!(text(rewrite_level_table([HEAD, TAIL].concat().as_bytes(), &[nav("$a", 1.0)], &[snd(1.0, "s", 2.0, 1.0)])),
                   [HEAD, &l("$a", "s", "2.0", "1.0"), TAIL].concat());
    }

    fn rec(name: &str, script: &str, item: &str, more: &str) -> String {
        format!("$Name: \"{name}\"\r\n$Script: \"{script}\"\r\n$Item: \"{item}\"\r\n$Navpoint: \"$n\"\r\n{more}\r\n")
    }
    const NEXT: &str = "// ---\r\n//\r\n#Level: \"other\"\r\n\r\n";
    #[test]
    fn g222_other_scripts_stay_in_place() {
        let start = "#Level Items\r\n\r\n#Level: \"m\"\r\n\r\n";
        let (a, b, c) = (rec("m-0", "m", "Old", ""), rec("m-1", "m_v2", "odd  Case", "+Count: 01\r\n+Event: \"m\" \"f\"\r\n// why\r\n\r\n"), rec("m-2", "M", "Gone", ""));
        let old = [start, &a, &b, &c, NEXT, &rec("o-0", "m", "Far", ""), "#End\r\n"].concat();
        let mut seen = Vec::new();
        let got = rewrite_level_items(old.as_bytes(), b"m", b"m", &mut |r| {
            seen.push(String::from_utf8(r.name.to_vec()).unwrap());
            if r.name == b"m-0" { Own::Write(vec![b"$Name: \"m-0\"".to_vec(), b"changed".to_vec()]) } else { Own::Drop }
        }, &mut || vec![vec![b"new".to_vec()]]);
        assert_eq!(text(got), [start, "$Name: \"m-0\"\r\nchanged\r\n\r\n", &b, "new\r\n\r\n", NEXT, &rec("o-0", "m", "Far", ""), "#End\r\n"].concat());
        assert_eq!(seen, ["m-0", "m-2"]);
        assert_eq!(text(rewrite_level_items(old.as_bytes(), b"m", b"m", &mut |_| Own::Keep, &mut Vec::new)), old);
        // two blank lines after the last record (masad): the new record goes between them, as the original writes it
        let old = [start, &a, "\r\n", NEXT, "#End\r\n"].concat();
        let got = rewrite_level_items(old.as_bytes(), b"m", b"m", &mut |_| Own::Keep, &mut || vec![vec![b"new".to_vec()]]);
        assert_eq!(text(got), [start, &a, "new\r\n\r\n", NEXT, "#End\r\n"].concat());
    }
    #[test]
    fn items_of_a_level_without_a_section() {
        let old = "#Level Items\r\n\r\n#End\r\nafter\r\n";
        let got = rewrite_level_items(old.as_bytes(), b"m", b"m", &mut |_| Own::Drop, &mut || vec![vec![b"x".to_vec()]]);
        assert_eq!(text(got), format!("#Level Items\r\n\r\n{}\r\n//\r\n#Level: \"m\"\r\n\r\nx\r\n\r\n#End\r\nafter\r\n", core::str::from_utf8(RULE).unwrap()));
    }
}
