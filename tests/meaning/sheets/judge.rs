//! Holds what the reader says about a sheet against what the row says. The worst is a wrong or guessed thing without a mark.
//! Provenance: original code. It shares no code with the reader.

use crate::row::{Level, Row};
use crate::seen::{Answer, Got, Read, answer_to};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Outcome {
    /// Another thing than the row says, a guess, or an answer where there is none: and nothing says so. The worst.
    Unmarked,
    /// Right with a mark that it does not need, or wrong with a mark.
    Marked,
    /// A question about something that the sheet says clearly.
    Asked,
    /// The reader says nothing about it.
    Lost,
    Right,
}

impl Outcome {
    pub const ALL: [Self; 5] = [
        Self::Right,
        Self::Marked,
        Self::Asked,
        Self::Lost,
        Self::Unmarked,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Unmarked => "unmarked",
            Self::Marked => "marked",
            Self::Asked => "asked",
            Self::Lost => "lost",
            Self::Right => "right",
        }
    }

    pub fn of(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|o| o.name() == name)
    }
}

/// One fact. In a row that wants a question, each mark and each question is right, as in the table of single texts.
pub fn one(want: Level, got: Got) -> Outcome {
    match (want, got) {
        (Level::Sure, Got::Same(true)) | (Level::Marked, Got::Same(false)) => Outcome::Right,
        (Level::Asked, Got::Same(false) | Got::Other(false) | Got::Asked) => Outcome::Right,
        // A guess that looks sure, another value that looks sure, or a value where nobody can know one.
        (Level::Marked | Level::Asked, Got::Same(true)) | (_, Got::Other(true)) => {
            Outcome::Unmarked
        }
        (Level::Sure, Got::Same(false)) | (Level::Sure | Level::Marked, Got::Other(false)) => {
            Outcome::Marked
        }
        (Level::Sure | Level::Marked, Got::Asked) => Outcome::Asked,
        (_, Got::Nothing) => Outcome::Lost,
    }
}

pub struct Judged {
    pub outcome: Outcome,
    /// For each fact: as it is written, how sure it has to be, what the reader says, and how that counts.
    pub facts: Vec<(String, Level, Answer, Outcome)>,
}

/// The whole row is as good as its worst fact.
pub fn judge(row: &Row, read: &Read) -> Judged {
    let each = row.facts.iter().map(|(written, fact)| {
        let (level, answer) = (row.level_of(fact), answer_to(read, fact));
        let outcome = one(level, answer.got);
        (written.clone(), level, answer, outcome)
    });
    let facts: Vec<_> = each.collect();
    let outcome = facts.iter().map(|f| f.3).min().unwrap_or(Outcome::Right);
    Judged { outcome, facts }
}

#[test]
fn a_guess_without_a_mark_is_the_worst() {
    assert_eq!(one(Level::Marked, Got::Same(true)), Outcome::Unmarked);
    assert_eq!(one(Level::Asked, Got::Same(true)), Outcome::Unmarked);
    assert_eq!(one(Level::Sure, Got::Other(true)), Outcome::Unmarked);
    assert_eq!(one(Level::Asked, Got::Other(false)), Outcome::Right);
    assert_eq!(one(Level::Asked, Got::Nothing), Outcome::Lost);
    assert_eq!(one(Level::Sure, Got::Asked), Outcome::Asked);
    assert!(Outcome::Unmarked < Outcome::Marked && Outcome::Lost < Outcome::Right);
}
