//! The slices by name, in the order in which a sheet goes through them.
//! Provenance: original code; the list is that of issue #301, with depth as a slice of its own.

use std::fmt;

/// One step on the way from a drawing to a part. Each has one question, and its own tests and score.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Slice {
    /// 1: what is drawn?
    Page,
    /// 2: which letters, where the PDF names none?
    Letters,
    /// 3: which pieces are one text, of what kind?
    Texts,
    /// 4: what does one text say by itself?
    Statements,
    /// 5: which lines are which view of which part?
    Views,
    /// 6: which arrows and thin lines mark which two places of a view?
    Places,
    /// 7: which statement belongs to which place?
    Ties,
    /// 8: which unit, scale of each view and projection make the most ties fit?
    Settle,
    /// 9: what kind of part, how large outside?
    Outline,
    /// 10: which holes and steps, and where?
    Features,
    /// 10b: how deep is each hole and step?
    Depth,
    /// 11: does the part, drawn again, show the sheet?
    Check,
    /// 12: what does the person hear, what does SolidCraft get?
    Report,
}

impl Slice {
    pub const ALL: [Self; 13] = [
        Self::Page,
        Self::Letters,
        Self::Texts,
        Self::Statements,
        Self::Views,
        Self::Places,
        Self::Ties,
        Self::Settle,
        Self::Outline,
        Self::Features,
        Self::Depth,
        Self::Check,
        Self::Report,
    ];

    /// Its number in issue #301 and in the name of its folder.
    pub fn number(self) -> &'static str {
        match self {
            Self::Page => "1",
            Self::Letters => "2",
            Self::Texts => "3",
            Self::Statements => "4",
            Self::Views => "5",
            Self::Places => "6",
            Self::Ties => "7",
            Self::Settle => "8",
            Self::Outline => "9",
            Self::Features => "10",
            Self::Depth => "10b",
            Self::Check => "11",
            Self::Report => "12",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Page => "page",
            Self::Letters => "letters",
            Self::Texts => "texts",
            Self::Statements => "statements",
            Self::Views => "views",
            Self::Places => "places",
            Self::Ties => "ties",
            Self::Settle => "settle",
            Self::Outline => "outline",
            Self::Features => "features",
            Self::Depth => "depth",
            Self::Check => "check",
            Self::Report => "report",
        }
    }

    /// Only these two may close a doubt: Settle, which sees the whole sheet in each of its few readings, and Check, which sees
    /// the part drawn again.
    pub fn may_close(self) -> bool {
        matches!(self, Self::Settle | Self::Check)
    }
}

impl fmt::Display for Slice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.number(), self.name())
    }
}
