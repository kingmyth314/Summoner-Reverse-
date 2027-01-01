//! Invented entries to look at the page with: no text of the game. Used by the tests, and in the game with `[Debug] EncyclopediaSample` = 1 (a few), 2 (a very full
//! book, with an entry of 600 answers) or 3 (none). Accents are the game font's numbers (`page::fold`).
use crate::encyclopedia::model::{Entry, Para, Part};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

fn entry(part: Part, title: &str, note: &str, body: Vec<Para>) -> Entry {
    Entry { part, key: format!("{part:?}/{title}"), title: title.into(), note: note.into(), body, hints: Vec::new() }
}
fn said(who: &str, place: &str, question: &str, text: &str) -> Para {
    Para::Said { who: who.into(), place: place.into(), question: question.into(), text: text.into() }
}
fn link(to: usize, text: &str) -> Para {
    Para::Link(to, text.into())
}
fn head(t: &str) -> Para {
    Para::Heading(t.into())
}

pub fn few() -> Vec<Entry> {
    let wall = "\"The old wall has a hole behind the mill. My father patched it with straw and good wishes.\" He spits. \"The straw is gone.\"";
    let drink = "\"The mason drinks more than he builds. Ask him what he did with the lime.\"";
    let mut hole = entry(Part::Quests, "The Hole in the Wall", "main story", alloc::vec![
        Para::Text("The mason of North Gate asks for help with a hole in the town wall. It is somewhere behind the mill.".into()),
        head("What people said"),
        said("Mason", "North Gate", "The wall?", wall),
        said("Miller", "North Gate", "The mill?", drink),
        head("See also"),
        link(3, "Mason"),
        link(4, "Miller"),
        link(6, "North Gate"),
    ]);
    hole.hints = ["Look around the north of the town.", "The miller knows more than he says.", "Go behind the mill at night and use the ladder."].map(String::from).into();
    let next = entry(Part::Quests, "Where next", "The Hole in the Wall", alloc::vec![Para::Note("The road goes on to the harbour.".into()), link(1, "The Hole in the Wall")]);
    alloc::vec![
        Entry { key: "next".into(), ..next },
        hole,
        entry(Part::Quests, "A Goat for the Baker", "finished", alloc::vec![Para::Text("The baker has his goat back.".into())]),
        entry(Part::People, "Mason", "North Gate", alloc::vec![said("Mason", "North Gate", "The wall?", wall), said("Mason", "North Gate", "Lime?", "\"Gone.\""), head("See also"), link(1, "The Hole in the Wall")]),
        entry(Part::People, "Miller", "North Gate", alloc::vec![said("Miller", "North Gate", "The mill?", drink), link(3, "Mason")]),
        entry(Part::People, "Zo\u{89} the M\u{81}ller's Daughter from Beyond the Seven Hills", "The Long Harbour Road", alloc::vec![said("Zo\u{89} the M\u{81}ller's Daughter from Beyond the Seven Hills", "The Long Harbour Road", "", "She hums.")]),
        entry(Part::Places, "North Gate", "you are here", alloc::vec![Para::Note("People you met here:".into()), link(3, "Mason"), link(4, "Miller")]),
    ]
}

/// A small, fixed row of numbers.
struct Dice(u32);
impl Dice {
    fn roll(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) as usize % n
    }
    fn words(&mut self, n: usize) -> String {
        const WORDS: [&str; 24] = ["lantern", "river", "the", "old", "a", "bridge", "and", "winter", "never", "stone", "my", "brother", "said", "of", "harbour", "bread", "to", "quiet", "bells", "in",
            "seven", "was", "gone", "Kettlewell"];
        (0..n).map(|_| WORDS[self.roll(WORDS.len())]).collect::<Vec<_>>().join(" ")
    }
}

pub fn many() -> Vec<Entry> {
    let mut d = Dice(7);
    let mut out = few();
    for (part, n, noun) in [(Part::Quests, 70, "Errand"), (Part::People, 420, "Speaker"), (Part::Places, 58, "Village"), (Part::Lore, 60, "Tale")] {
        for i in 0..n {
            let len = d.roll(4) + 1;
            let title = format!("{noun} {i} {}", d.words(len));
            let answers = if part == Part::Lore && i == 0 { 600 } else { 1 + d.roll(12) };
            let mut body = alloc::vec![Para::Text(d.words(30))];
            for _ in 0..answers {
                let (who, q, len) = (format!("Speaker {}", d.roll(40)), format!("{}?", d.words(2)), 10 + d.roll(60));
                body.push(said(&who, "Village", &q, &format!("\"{}.\" {}.", d.words(len), d.words(5))));
            }
            body.push(head("See also"));
            for _ in 0..3 {
                let to = d.roll(400);
                body.push(link(to, &format!("Entry {to}")));
            }
            let note = match part {
                Part::Quests if i % 3 == 0 => "finished".into(),
                Part::People => d.words(2),
                _ => String::new(),
            };
            let mut e = entry(part, &title, &note, body);
            if part == Part::Quests {
                e.hints = (0..3).map(|_| d.words(12)).collect();
            }
            out.push(e);
        }
    }
    out
}
