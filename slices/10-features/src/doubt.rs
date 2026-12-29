//! What this slice can be in doubt about, as data: no sentence, so that no code steers by words. The report (slice 12) gives
//! each its sentence for the person.
//! Provenance: original code. The cases follow docs/decisions/317-features-slice.md.

/// A reading, a view and a feature are named by their numbers in what the slice got and gives.
#[derive(Clone, Debug, PartialEq)]
pub enum Doubt {
    /// So many lines of this view are explained by no edge of the body and by no feature. `Rest` names each of them.
    LinesLeft { view: usize, count: usize },
    /// The view is in line with no other, or has no scale: it is not looked at.
    ViewNotUsed { view: usize },
    /// At its scale the view is not as long as the body.
    ViewAndBody { view: usize },
    /// The outline of the view is not closed, or it cuts away more of its box than it leaves.
    Outline { view: usize },
    /// A length of the body is open, so the drawing gives it.
    BodyFromDrawing { axis: usize },
    /// No number says where it is: the place is taken from the drawing.
    PlaceFromDrawing,
    /// No number says how large it is: the size is taken from the drawing.
    SizeFromDrawing,
    /// The number is not as long as its line.
    NumberAndLine { reading: usize },
    /// Two sizes give one place two values.
    TwoNumbers { reading: usize },
    /// Which way the size measures is not told: both ways or no way fit its number.
    WhichWay { reading: usize },
    /// The count of the note is not the number of shapes that are drawn alike.
    Count {
        reading: usize,
        said: u32,
        drawn: u32,
    },
    /// One size at one of several shapes that are drawn alike, and no count: it is given to each.
    NoCount { reading: usize },
    /// A word of the note is not known to the slice.
    NotUnderstood { reading: usize },
    /// A size or a note has a place or a value that nothing uses.
    NotUsed { reading: usize },
    /// The note has no value that can be used.
    NoValue { reading: usize },
    /// This view shows the walls of other features and none of this one.
    NoWalls { view: usize },
    /// The walls in this view are in several pieces, or differ from those of another view.
    WallsDiffer { view: usize },
    /// The note names a counterbore, countersink or spotface, and no round of that size is drawn around the hole.
    MouthNotDrawn { reading: usize },
    /// The page has more lines than a drawing has, or a place on it is no number: nothing was looked at.
    PageNotRead,
    /// A round around the same middle as others, and nothing says what it is: taken as the mouth of the hole inside.
    MouthAssumed,
}
