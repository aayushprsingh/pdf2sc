//! What this slice hands on: each thing that is cut out of the body, as a flat shape and the edge of the body along which it is
//! pushed through, and the lines that nothing explains. How far each goes is the question of slice 10b; what the other views show
//! of it stands here as `seen`, because the same look explains their lines.
//! All lengths are mm from the lower left front corner of the body: x to the right, y away, z up, as the truth of the made-up
//! sheets has it. Provenance: original code.

use crate::frame::Frame;
use crate::words::{Mouth, Thread};
use pdf2sc_sheet::{Carries, Claim, Raised};

/// The flat shape, in the two edges of the body that are not `axis`, the lower one first.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// A circle. Its middle may lie on a face of the body or outside: then what is cut is the piece inside (a round groove).
    Round { diameter: f64 },
    /// Two half circles and two lines; `long` from end to end, along the edge `along` of the body.
    Slot { long: f64, wide: f64, along: usize },
    /// A box that the outline lacks: from `low` to `high`.
    Step { low: [f64; 2], high: [f64; 2] },
    /// On a turned part: from `from` to `to` along the axis all is turned off down to this diameter.
    Ring { diameter: f64, from: f64, to: f64 },
}

/// What kind of thing it is, with each number that its note has beyond the shape.
#[derive(Clone, Debug, PartialEq)]
pub enum Role {
    Hole,
    /// The mouth of the hole `of`; `angle`: the whole cone of a countersink, in degrees.
    Mouth {
        kind: Mouth,
        of: Option<usize>,
        angle: Option<f64>,
    },
    /// A hole with a thread. The shape has the round that is drawn or the drill that the note names; the thread keeps its name,
    /// its pitch, how deep it is in mm, and whether it is left-hand.
    Tapped(Thread),
    Slot,
    Step,
    Groove,
    Ring,
}

/// What another view shows of a feature: from where to where it goes along its axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub view: usize,
    pub from: f64,
    pub to: f64,
    /// A number says where it ends (true), or only the line does: for `from` and for `to`.
    pub numbered: [bool; 2],
    /// A line across closes it there: a floor. For `from` and for `to`.
    pub closed: [bool; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Feature {
    pub shape: Shape,
    pub role: Role,
    /// The edge of the body along which it is cut: 0 x, 1 y, 2 z.
    pub axis: usize,
    /// Its middle in the two other edges, the lower one first. For a ring: the axis of the part.
    pub at: [f64; 2],
    /// The view that has its shape.
    pub view: usize,
    /// The readings of slice 4 that speak of it, by their numbers.
    pub said: Vec<usize>,
    pub seen: Vec<Seen>,
    /// The pattern that it is one of.
    pub pattern: Option<usize>,
    /// Its note says FAR SIDE: it begins at the face that the view does not show.
    pub far_side: bool,
    /// Its shape is drawn with dashes: it is behind something.
    pub hidden: bool,
}

/// Features that are one thing: alike, by one note with a count.
#[derive(Clone, Debug, PartialEq)]
pub struct Pattern {
    pub members: Vec<usize>,
    /// They stand on a circle around this middle, of this diameter in mm.
    pub circle: Option<([f64; 2], f64)>,
    /// The reading that has the count.
    pub reading: Option<usize>,
}

/// A line or a round of the page that nothing explains, by its view and its number in `Drawn`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Left {
    Line { view: usize, line: usize },
    Round { view: usize, arc: usize },
}

/// What is left over of the sheet: it is handed on, and its claim has the doubts that belong to no single feature.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rest {
    pub lines: Vec<Left>,
    /// The readings whose place or value nothing used.
    pub readings: Vec<usize>,
    /// The views in line with the others that could not be laid on the body (say, a view that is broken): what they show is not
    /// among the features. While one is here, the features are not all, and no part may be made without a question.
    pub unread: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Features<D> {
    /// None: no view could be looked at, and the rest says why.
    pub frame: Option<Frame>,
    pub features: Vec<Claim<Feature, D>>,
    pub patterns: Vec<Pattern>,
    pub rest: Claim<Rest, D>,
}

impl<D> Carries<D> for Features<D> {
    fn doubts_into<'a>(&'a self, all: &mut Vec<&'a Raised<D>>) {
        self.features.doubts_into(all);
        self.rest.doubts_into(all);
    }
}
