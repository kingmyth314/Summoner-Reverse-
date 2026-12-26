//! Runs the case file of tools/saveedit-compare.mjs with the Rust engine; driver.c does the same with the C engine, line for line.
//!   saveedit-compare CASES TABLES.VPP [--verbose]
//! Case lines (tab-separated; texts as hexadecimal Latin-1):
//!   S PATH                  open a save; B LENGTH AT:BYTE,...  the same save cut to LENGTH with those bytes changed
//!   P                       everything the document reads
//!   E OUT|- KIND=VALUE...   the engine's edits; D OUT|- FIELD... the document's; OUT = also write the new save there
//!   T                       everything read from the tables
//! One answer line per case line.
extern crate alloc;
#[path = "../../../src/rust/pathfinding/src/save_edit/mod.rs"]
#[allow(dead_code, unused_imports)]
mod save_edit;

use save_edit::{apply, files, Document, Edited, Field, Op, OpKind, Refused, Save, Stat, Tables, Text, LEVEL_COUNT, LEVEL_NAMES};
use std::io::Write;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn fnv(h: &mut u64, d: &[u8]) {
    for b in d {
        *h = (*h ^ *b as u64).wrapping_mul(0x100_0000_01b3);
    }
}
const START: u64 = 0xcbf2_9ce4_8422_2325;

struct Out {
    verbose: bool,
}
impl Out {
    fn digest(&self, d: &[u8]) -> String {
        if self.verbose {
            return hex(d);
        }
        let mut h = START;
        fnv(&mut h, d);
        format!("{h:016x}:{}", d.len())
    }
    fn no(&self, why: &[u8]) -> String {
        format!("no\t{}", hex(why))
    }
    /// What changed: how many bytes, and a digest of their places and values.
    fn yes(&self, base: &[u8], new: &[u8], log: &[Text]) -> String {
        let (mut n, mut h) = (0, START);
        assert_eq!(base.len(), new.len());
        for (i, (a, b)) in base.chunks(64).zip(new.chunks(64)).enumerate() {
            if a != b {
                for (k, (x, y)) in a.iter().zip(b).enumerate() {
                    if x != y {
                        n += 1;
                        fnv(&mut h, &((i * 64 + k) as u32).to_le_bytes());
                        fnv(&mut h, &[*y]);
                    }
                }
            }
        }
        let mut all = log.join(&b'\n');
        all.push(b'\n');
        format!("ok\t{n}\t{h:016x}\t{}", self.digest(&all))
    }
}

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}
fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap()).collect()
}

/// A file of a .vpp packfile (tools/vpp.mjs): a directory of 64-byte entries from 0x800, the files after it at 2 KB steps.
fn packed(vpp: &[u8], name: &[u8]) -> Option<Vec<u8>> {
    let word = |at: usize| Some(u32::from_le_bytes(vpp.get(at..at + 4)?.try_into().ok()?) as usize);
    let count = word(8)?;
    let mut at = 0x800 + count.div_ceil(32) * 0x800;
    let mut found = None;
    for i in 0..count {
        let e = vpp.get(0x800 + i * 0x40..)?.get(..0x40)?;
        let size = word(0x800 + i * 0x40 + 0x3c)?;
        let n = e[..0x3c].split(|c| *c == 0).next()?;
        if n.eq_ignore_ascii_case(name) {
            found = vpp.get(at..at + size).map(<[u8]>::to_vec);
        }
        at += size.div_ceil(0x800) * 0x800;
    }
    found
}

fn dump_tables(t: &Tables) -> Vec<u8> {
    let mut o = Vec::new();
    for d in t.items() {
        o.extend(format!("item {:08x} {} {}\n", d.hash, hex(&d.name), d.charges).bytes());
    }
    for (i, name) in LEVEL_NAMES.iter().enumerate() {
        let l = t.level(i).unwrap();
        o.extend(format!("level {name} {} {} {}\n", l.ints, l.floats, l.layers).bytes());
        for f in &l.flags {
            o.extend(format!("flag {:08x} {}\n", f.hash, hex(&f.name)).bytes());
        }
    }
    for q in &t.quests {
        o.extend(format!("quest {} {} {:08x}\n", hex(&q.name), q.main as i32, q.ended_by.unwrap_or(0)).bytes());
    }
    for w in &t.warnings {
        o.extend(format!("warning {}\n", hex(w)).bytes());
    }
    o.extend(format!("missing {}\n", t.missing_levels).bytes());
    o
}

fn dump_document(d: &Document) -> Vec<u8> {
    let mut o = Vec::new();
    let value = |f: Field| hex(&d.field(f).unwrap().value);
    let h = d.header();
    o.extend(format!("header {} {} {:08x}\n", hex(&h.level), hex(&h.script), h.level_time.to_bits()).bytes());
    o.extend(format!("description {}\ngold {}\n", value(Field::Description), value(Field::Gold)).bytes());
    for (member, m) in d.members().iter().enumerate() {
        o.extend(format!("member {} {} {}", hex(&m.label), m.record, m.dead as i32).bytes());
        for stat in Stat::ALL {
            let i = d.field(Field::Stat { member, stat }).unwrap();
            o.extend(format!(" {}{}", hex(&i.value), if i.locked.is_some() { "!" } else { "" }).bytes());
        }
        for id in 0..36 {
            o.extend(format!(" {}", value(Field::Skill { member, id })).bytes());
        }
        o.push(b'\n');
    }
    for i in d.fields(save_edit::Group::Inventory) {
        let Field::Item(hash) = i.field else { panic!() };
        o.extend(format!("held {hash:08x} {} {}\n", hex(&i.value), i.locked.is_none() as i32).bytes());
    }
    // Every group, field and warning is made once, so that a damaged save goes through all of them.
    for g in d.groups() {
        assert!(!d.group_label(g).is_empty() && !d.fields(g).is_empty() || g == save_edit::Group::Inventory);
    }
    std::hint::black_box((d.addable_items().len(), d.items_without_charges(), d.save().thumbnail().map(<[u8]>::len)));
    match d.no_flags_reason() {
        Some(why) => o.extend(format!("no flags: {}\n", hex(why)).bytes()),
        None => {
            for level in 0..LEVEL_COUNT {
                let mut line = format!("flags {level} ");
                for i in d.fields(save_edit::Group::Flags(level)) {
                    line.push(if i.locked.is_some() { 'x' } else { i.value[0] as char });
                }
                line.push('\n');
                o.extend(line.bytes());
            }
        }
    }
    o
}

fn engine(save: &Save, t: &Tables, args: &[&str]) -> Result<Edited, Refused> {
    let op = |a: &&str| {
        let (kind, value) = a.split_once('=').unwrap();
        Op { kind: *OpKind::ALL.iter().find(|k| k.name() == kind).unwrap(), value: unhex(value) }
    };
    apply(save, t, &args.iter().map(op).collect::<Vec<_>>())
}

fn document(d: &mut Document, args: &[&str]) -> Result<Edited, Refused> {
    d.revert();
    for a in args {
        let p: Vec<&str> = a.split(':').collect();
        let n = |i: usize| p[i].parse::<usize>().unwrap();
        let hash = |i: usize| u32::from_str_radix(p[i], 16).unwrap();
        match p[0] {
            "desc" => d.set(Field::Description, &unhex(p[1]))?,
            "gold" => d.set(Field::Gold, &unhex(p[1]))?,
            "stat" => d.set(Field::Stat { member: n(1), stat: Stat::ALL[n(2)] }, &unhex(p[3]))?,
            "skill" => d.set(Field::Skill { member: n(1), id: n(2) }, p[3].as_bytes())?,
            "item" => d.set(Field::Item(hash(1)), p[2].as_bytes())?,
            "add" => d.add_item(hash(1), p[2].parse().unwrap())?,
            "flag" => d.set(Field::Flag { level: n(1), index: n(2) }, p[3].as_bytes())?,
            other => panic!("{other}"),
        }
    }
    d.build()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = Out { verbose: args.iter().any(|a| a == "--verbose") };
    let vpp = std::fs::read(&args[2]).unwrap();
    let tables = Rc::new(Tables::load(&mut |name| packed(&vpp, name), b"english"));
    let mut stdout = std::io::BufWriter::new(std::io::stdout().lock());
    let mut base: Vec<u8> = Vec::new();
    let mut save: Result<Save, Text> = Err(Text::new());
    let mut doc: Result<Document, Text> = Err(Text::new());
    let (mut slowest, mut slow_line) = (Duration::ZERO, 0);
    for (number, line) in std::fs::read_to_string(&args[1]).unwrap().lines().enumerate() {
        let begin = Instant::now();
        let f: Vec<&str> = line.split('\t').collect();
        let answer = match f[0] {
            "T" => out.digest(&dump_tables(&tables)),
            "S" | "B" => {
                let mut data;
                if f[0] == "S" {
                    base = files::read(f[1].as_bytes()).unwrap();
                    data = base.clone();
                } else {
                    data = base[..f[1].parse::<usize>().unwrap().min(base.len())].to_vec();
                    for change in f[2].split(',').filter(|c| !c.is_empty()) {
                        let (at, b) = change.split_once(':').unwrap();
                        if let Some(p) = data.get_mut(at.parse::<usize>().unwrap()) {
                            *p = b.parse().unwrap();
                        }
                    }
                }
                save = Save::from_bytes(data.clone());
                doc = Document::open(data, tables.clone());
                format!("{}\t{}", save.as_ref().map_or_else(|e| out.no(e), |_| "ok".into()), doc.as_ref().map_or_else(|e| out.no(e), |_| "ok".into()))
            }
            "P" => doc.as_ref().map_or("no document".into(), |d| out.digest(&dump_document(d))),
            "E" | "D" => {
                let result = match (f[0], &save, &mut doc) {
                    ("E", Ok(s), _) => Some(engine(s, &tables, &f[2..])),
                    ("D", _, Ok(d)) => Some(document(d, &f[2..])),
                    _ => None,
                };
                match (result, &save) {
                    (Some(Ok(new)), Ok(s)) => {
                        if f[1] != "-" {
                            files::write_new(f[1].as_bytes(), new.save.bytes()).unwrap();
                        }
                        out.yes(s.bytes(), new.save.bytes(), &new.log)
                    }
                    (Some(Err(why)), _) => {
                        assert!(!why.plain.is_empty());
                        out.no(&why.engine)
                    }
                    _ => "no save".into(),
                }
            }
            other => panic!("{other}"),
        };
        let took = begin.elapsed();
        if took > slowest {
            (slowest, slow_line) = (took, number + 1);
        }
        writeln!(stdout, "{answer}").unwrap();
        if f[0] == "B" {
            stdout.flush().unwrap();
        }
    }
    stdout.flush().unwrap();
    eprintln!("slowest case: {:.1} ms (line {slow_line})", slowest.as_secs_f64() * 1000.0);
}
