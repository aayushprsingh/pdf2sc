//! What was read in one text: a size with its tolerance and its count, an angle, or a note such as a thread.
//! Provenance: the fields are those that `size` and `note` in `web/page/read-words.js`, of this repository, give.

use super::Unit;
use super::doubt::Doubt;
use super::kinds::Proof;
use super::value::Tolerance;

/// What a note is about: it has no value that a line could have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum About {
    Thread,
    Depth,
    /// A chamfer, or the hole that a screw goes through.
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Length,
    Diameter,
    Radius,
    Angle,
    Note(About),
}

/// 10 x 60: ten times 60, or a slot of 10 by 60.
#[derive(Clone, Debug, PartialEq)]
pub struct Either {
    pub n: u32,
    /// Is it written as two sides are, with blanks around the X or without any?
    pub apart: bool,
    pub number: String,
}

#[derive(Clone, Debug)]
pub struct Reading {
    pub sort: Sort,
    pub text: String,
    pub value: Option<f64>,
    pub tolerance: Option<Tolerance>,
    pub count: u32,
    /// The drawing says how often it is there, also when that is once.
    pub counted: bool,
    /// What else the number can be.
    pub others: Vec<String>,
    pub doubts: Vec<Doubt>,
    /// What a person should know, and that asks nothing.
    pub told: Vec<String>,
    /// Words that go into the name of the size.
    pub words: Vec<String>,
    /// The unit that stands at the number itself, or that two numbers for one size say.
    pub unit: Option<Unit>,
    /// Its value was converted from the other unit than that of the sheet, and why.
    pub other: Option<Proof>,
    /// Then its limits as they are written, in its own unit.
    pub written: Option<Tolerance>,
    /// The one limit that is written.
    pub one_side: Option<String>,
    /// Two texts can be its other limit: none is taken.
    pub halves: bool,
    pub reference: bool,
    /// A sign says that it is a size.
    pub signed: bool,
    /// A number among other words: it counts only when it stands at a line.
    pub loose: bool,
    pub either: Option<Either>,
    /// A thread that can also be a range.
    pub range: bool,
    /// Its sign Ø is the letter n in the file.
    pub letter: bool,
}

impl Reading {
    pub fn new(sort: Sort, text: impl Into<String>) -> Self {
        Self {
            sort,
            text: text.into(),
            value: None,
            tolerance: None,
            count: 1,
            counted: false,
            others: Vec::new(),
            doubts: Vec::new(),
            told: Vec::new(),
            words: Vec::new(),
            unit: None,
            other: None,
            written: None,
            one_side: None,
            halves: false,
            reference: false,
            signed: false,
            loose: false,
            either: None,
            range: false,
            letter: false,
        }
    }

    /// A text with a number that no rule knows. It is shown when it stands at a line, without a value.
    pub fn nothing(text: &str, loose: bool, doubt: Doubt) -> Self {
        Self {
            loose,
            doubts: vec![doubt],
            ..Self::new(Sort::Length, text)
        }
    }

    /// Whether it is such a text.
    pub fn is_unread(&self) -> bool {
        let unread = |d: &Doubt| matches!(d, Doubt::Unread(_) | Doubt::Strange);
        self.doubts.iter().any(unread)
    }

    pub fn is_size(&self) -> bool {
        !matches!(self.sort, Sort::Note(_))
    }

    pub fn is_plain(&self) -> bool {
        self.is_size() && self.sort != Sort::Angle
    }

    pub fn is_round(&self) -> bool {
        matches!(self.sort, Sort::Diameter | Sort::Radius)
    }

    pub fn doubt(&mut self, doubt: Doubt) {
        if !self.doubts.contains(&doubt) {
            self.doubts.push(doubt);
        }
    }

    pub fn word(&mut self, word: impl Into<String>) {
        let word = word.into();
        if !word.is_empty() {
            self.words.push(word);
        }
    }

    /// How many letters its name has with this one more.
    pub fn name_with(&self, more: &str) -> usize {
        let own = self.words.iter().map(|w| w.chars().count() + 2);
        own.sum::<usize>() + more.chars().count()
    }
}
