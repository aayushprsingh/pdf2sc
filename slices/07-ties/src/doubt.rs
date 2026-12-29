//! What this slice can find doubtful about a tie or a scale. Each has one plain sentence for the person, which says what to do.
//! The program that uses the slice has its own list of doubts and takes these into it (`From<Doubt>`).
//! Provenance: original code.

/// A doubt of slices 6 to 8. The numbers in it are in the unit of the sheet, as the drawing has them.
#[derive(Clone, Debug, PartialEq)]
pub enum Doubt {
    /// The number stands at no dimension line and at no leader that was found.
    NoPlace,
    /// A second place is as good, or the place is hardly better than none. The candidates are the others of the claim.
    AsGood,
    /// The line is not as long as the number says, at the scale of its view.
    NotAsLong { line_says: f64 },
    /// Nothing checks the number: no two sizes of its view agree on a scale, and the sheet names none.
    NoScale,
    /// The numbers of a row do not add up to the number over all of them.
    RowOff { parts_say: f64 },
    /// The same two edges have another number in a view that stands in line.
    OtherView { says: f64 },
    /// The limit of steps was used up before the second best was known.
    NotProven,
    /// Another scale of the view fits as many sizes.
    OtherScale,
    /// The arrow of the note ends at another round on the same middle, and no number of the note is for that one.
    OtherRound,
    /// The line of the note ends beside none of its rows: the words that stood at its end may be lost.
    RowLost,
}

impl Doubt {
    /// One sentence for the person.
    pub fn words(&self) -> String {
        match self {
            Self::NoPlace => {
                "No dimension line was found for this number. Say what it measures.".into()
            }
            Self::AsGood => "This number can belong to two places. Choose the right one.".into(),
            Self::NotAsLong { line_says } => format!(
                "The line of this size is drawn {line_says:.4} long, not as long as its number. Check the number."
            ),
            Self::NoScale => {
                "No other size of this view says how large it is drawn. Check this number.".into()
            }
            Self::RowOff { parts_say } => format!(
                "The sizes of this row add up to {parts_say:.4}, not to the size over all of them. Check them."
            ),
            Self::OtherView { says } => {
                format!(
                    "Another view gives {says:.4} for the same two edges. Check which one holds."
                )
            }
            Self::NotProven => {
                "The drawing has too many sizes to be sure of this one. Check its place.".into()
            }
            Self::OtherScale => "Two scales fit this view as well. Say which one holds.".into(),
            Self::OtherRound => "The arrow of this size points at another circle around the same middle. Check which circle it means.".into(),
            Self::RowLost => "The line of this note ends where no words stand. Check that no row of the note is missing.".into(),
        }
    }

    /// A short name, for a list.
    pub fn name(&self) -> &'static str {
        match self {
            Self::NoPlace => "no-place",
            Self::AsGood => "as-good",
            Self::NotAsLong { .. } => "not-as-long",
            Self::NoScale => "no-scale",
            Self::RowOff { .. } => "row-off",
            Self::OtherView { .. } => "other-view",
            Self::NotProven => "not-proven",
            Self::OtherScale => "other-scale",
            Self::OtherRound => "other-round",
            Self::RowLost => "row-lost",
        }
    }
}
