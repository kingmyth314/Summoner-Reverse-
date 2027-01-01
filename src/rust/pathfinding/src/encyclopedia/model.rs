//! What the lanes of the encyclopedia hand each other (round 23, src/rust/notes/round23-plan.md). Plain data, no game calls.
use alloc::string::String;
use alloc::vec::Vec;

/// One question and its answer, as the party heard it.
#[derive(Clone, Debug, PartialEq)]
pub struct Heard {
    /// The speaker as shown, without the table's "#..." mark, and the name with it.
    pub who: String,
    pub who_key: String,
    /// The level (index and shown name) and the script whose table holds it.
    pub level: i32,
    pub place: String,
    pub script: String,
    /// The topic's name in the table, and what the player says.
    pub topic: String,
    pub question: String,
    pub lines: Vec<Line>,
    /// Quests this topic opens and closes.
    pub opens: Vec<i32>,
    pub closes: Vec<i32>,
    /// Worked out from an older save, not recorded.
    pub inferred: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// Empty: `Heard::who`; else the member of the party who speaks.
    pub who: String,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestState {
    Open,
    /// It was in the journal and is not any more.
    Done,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Quest {
    pub id: i32,
    pub name: String,
    pub main: bool,
    pub state: QuestState,
    /// The journal's text now, and the number of its stage in the table (from 0).
    pub text: String,
    pub stage: usize,
    /// The last stage whose flag is set, also when one before it is not: above `stage`, the journal's text is behind the story.
    pub reached: usize,
}
/// A level the party has been to.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub level: i32,
    pub name: String,
}
/// Everything the party knows, worked out from the running game when the book is opened.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Book {
    pub heard: Vec<Heard>,
    pub quests: Vec<Quest>,
    pub places: Vec<Place>,
    /// The level the party is in.
    pub here: i32,
    /// Of the flags and items that `hints::asks` names: the flags that are set in any level, and the items the party carries.
    pub flags: Vec<&'static str>,
    pub items: Vec<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Quests,
    People,
    Places,
    Lore,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Para {
    Heading(String),
    /// The game's own text.
    Text(String),
    /// Heard from someone: who, where, the question, the answer.
    Said { who: String, place: String, question: String, text: String },
    /// Our own words.
    Note(String),
    /// A link to another entry: its number in the list `guide::entries` gave, and the text to show.
    Link(usize, String),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub part: Part,
    /// The same for the same subject in every run: the page remembers with it what was read.
    pub key: String,
    pub title: String,
    /// A word beside the title in the list: "finished", the place of a person.
    pub note: String,
    pub body: Vec<Para>,
    /// Steps of help, shown one by one and only when the player asks.
    pub hints: Vec<String>,
}

/// A small invented book for tests and for looking at the page: no text of the game.
pub fn sample() -> Book {
    let said = |who: &str, level, place: &str, topic: &str, text: &str| Heard {
        who: who.into(), who_key: who.into(), level, place: place.into(), script: "invented".into(), topic: topic.into(), question: topic.into(),
        lines: alloc::vec![Line { who: String::new(), text: text.into() }], opens: Vec::new(), closes: Vec::new(), inferred: false,
    };
    let mut wall = said("Mason", 1, "North Gate", "The wall?", "\"The old wall has a hole behind the mill.\"");
    wall.opens.push(100);
    Book {
        heard: alloc::vec![wall, said("Miller", 1, "North Gate", "The mill?", "\"The mason drinks more than he builds.\"")],
        quests: alloc::vec![Quest { id: 100, name: "The Hole in the Wall".into(), main: false, state: QuestState::Open, text: "Find the hole behind the mill.".into(), stage: 0, reached: 0 }],
        places: alloc::vec![Place { level: 1, name: "North Gate".into() }],
        here: 1,
        ..Book::default()
    }
}
