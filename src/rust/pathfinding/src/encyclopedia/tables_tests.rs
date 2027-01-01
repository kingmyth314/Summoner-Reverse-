//! Invented tables only: no text of the game.
use super::*;

pub const MILL: &str = "// invented\r\n/* a mill */\r\n$Character: \"Miller#1\"\r\n+Move in time: 500\r\n+Flags: \"CFLAG_Persistent\" \"cflag_important\"\r\n\
+Topic: {\"Good day.\"}\r\n+NPCText: {\"The wheel turns.\"}\r\n\t+Event: \"wheel_seen\"\r\n+JosephText: {He nods.}\r\n\
+add topic: {\"The mill?\"#2} {\"Bread?\"}\r\n+Unhide Topic: {\"Flour?\"} From: \"Baker\"\r\n+Unhide quest: { \"Lost Sack\" }\r\n+Set important: \"Baker\"\r\n\
+Topic: {\"The mill?\"#2} +Hidden\r\n+NPCText: \"Old Voice\" {Creak.}\r\n+Unhide by gold: {\"Bread?\"} -5\r\n+AddXP: 0x1F \"Flece\"\r\n+Clear important\r\n\
+Topic: {\"Bread?\"} +Shop\r\n\
$Initial topics: {\"Good day.\"}\r\n\r\n\
$Character: \"Baker\"\r\n+Topic: {\"Flour?\"}\r\n+NPCText: {\"None left.\"}\r\n+Farewell\r\n+Topic: {Hail}\r\n+NPCText: {A nod.}\r\n+Set hail topic: {\"Flour?\"} For: \"Baker\"\r\n\
$Initial topics: {Hail} {\"Flour?\"}\r\n$End";

#[test]
fn a_table() {
    let t = parse(MILL.as_bytes()).unwrap();
    let (m, b) = (&t.speakers[0], &t.speakers[1]);
    assert_eq!((m.name.as_slice(), m.important, m.persistent, m.greeting), (&b"Miller#1"[..], true, true, Some(0)));
    assert_eq!((b.name.as_slice(), b.important, b.persistent, b.greeting), (&b"Baker"[..], false, false, Some(1)));
    // a farewell of its own comes last, unless the table has one
    assert_eq!((m.topics.len(), b.topics.len()), (4, 2));
    assert!(m.topics[3].farewell && m.topics[3].initial && m.topics[3].lines.is_empty() && m.topics[3].name == FAREWELL);
    let day = &m.topics[0];
    assert_eq!(day.lines, [Line { who: Who::Speaker, text: b"\"The wheel turns.\"".to_vec() }, Line { who: Who::Member("Joseph"), text: b"He nods.".to_vec() }]);
    assert_eq!((day.events.as_slice(), &day.refs[ADD], &day.refs[UNHIDE]), (&[b"wheel_seen".to_vec()][..], &alloc::vec![(0, 1), (0, 2)], &alloc::vec![(1, 0)]));
    assert_eq!((day.unhide_quests.as_slice(), day.set_important.as_slice()), (&[b"Lost Sack".to_vec()][..], &[1][..]));
    let mill = &m.topics[1];
    assert_eq!((mill.question(), mill.hidden, mill.initial), (&b"\"The mill?\""[..], true, false));
    assert_eq!((mill.lines[0].who.clone(), mill.toggles.as_slice(), mill.clear_important.as_slice()), (Who::Other(b"Old Voice".to_vec()), &[b"\"Bread?\"".to_vec()][..], &[0][..]));
    assert!(m.topics[2].shop);
    assert_eq!((b.topics[1].refs[SET_HAIL].as_slice(), b.topics[0].initial), (&[(1, 0)][..], true));
}

#[test]
fn what_the_game_refuses() {
    let bad = |from: &str, to: &str| {
        assert!(MILL.contains(from), "{from}");
        assert_eq!(parse(MILL.replacen(from, to, 1).as_bytes()), None, "{from} -> {to}");
    };
    bad("$End", "");
    bad("Baker", "Miller#1"); // nobody has the topic any more, or the speaker is there twice
    bad("$Character: \"Baker\"", "$Character: \"miller#1\"");
    bad("+Topic: {\"Bread?\"}", "+Topic: {\"THE MILL?\"#2}");
    bad("{He nods.}", "{}");
    bad("{He nods.}", "{He\r\nnods.}");
    bad("{He nods.}", "He nods.");
    bad("For: \"Baker\"", "For: \"Nobody\"");
    bad("$Initial topics: {Hail}", "$Initial topics: {Rain}");
    bad("cflag_important", "cflag_other");
    bad("-5", "five");
    bad(" +Shop", "");
    bad("He nods.", &"x".repeat(TEXT));
    assert!(parse(MILL.replacen("He nods.", &"x".repeat(TEXT - 1), 1).as_bytes()).is_some());
    assert_eq!(parse(b""), None);
    assert_eq!(parse(b"$End"), Some(Table::default()));
}

/// No table makes it stop: every cut, and every byte changed.
#[test]
fn it_never_stops_the_game() {
    let t = MILL.as_bytes();
    for n in 0..t.len() {
        assert_eq!(parse(&t[..n]), None, "{n}");
        for c in [0u8, b'{', b'"', b'\r', b'/', 0xff] {
            let mut v = t.to_vec();
            v[n] = c;
            parse(&v);
        }
    }
}
