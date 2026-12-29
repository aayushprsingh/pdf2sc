//! What the slices of the lines hand on: views (5), places (6) and ties (7).
//! Provenance: original code. The fields follow the labels of the made-up sheets (tests/sheets/README.md): a view has a name
//! and a box, a size has the two points that it measures between and the number of its view.

use crate::claim::{Claim, Raised};
use crate::kept::Carries;
use crate::{Area, Point};

/// Which way the views of a sheet stand to each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Projection {
    First,
    Third,
}

/// Slice 5: the lines that are one view of one part. Found from the lines alone: no size has a say.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub area: Area,
    /// The part that it shows, counted from 0: a sheet can show several.
    pub part: usize,
    /// The views of the same part that it lines up with, by their numbers.
    pub in_line: Vec<usize>,
}

/// Slice 5: all views of a sheet, and the projections that their places fit. Which one holds is chosen by slice 8.
#[derive(Clone, Debug, PartialEq)]
pub struct Views<D> {
    pub views: Vec<Claim<View, D>>,
    pub fit: Vec<Projection>,
}

impl<D> Carries<D> for Views<D> {
    fn doubts_into<'a>(&'a self, all: &mut Vec<&'a Raised<D>>) {
        self.views.doubts_into(all);
    }
}

/// What the marks of a place show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shows {
    /// The way between two places.
    Length,
    /// A round, by its middle and its radius on the page.
    Round { middle: Point, radius: f64 },
    /// An angle, by its corner.
    Angle { corner: Point },
}

/// Slice 6: two places of a view that a size can be between, found from arrows and thin lines alone: no number has a say.
#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    /// The view that it is in, by its number. None: it is in no view.
    pub view: Option<usize>,
    /// The places that are meant: the edges, corners or middles from which the extension lines come, not the tips of the arrows.
    pub from: Point,
    pub to: Point,
    pub shows: Shows,
}

/// Slice 7: a statement at its place. The evidence stays apart, and the second best place is the first of the others of its
/// claim.
#[derive(Clone, Debug, PartialEq)]
pub struct Tied {
    /// The reading of slice 4, by its number.
    pub reading: usize,
    /// The span of slice 6, by its number. None: no place was found, and a doubt says so.
    pub span: Option<usize>,
    /// The number stands at the place, as a person would write it there.
    pub stands: bool,
    /// The number is as long as its line, at the scale of its view. None: no scale is known yet.
    pub fits: Option<bool>,
}
