//! The seams between the slices of the way from a drawing to a part (#301): what one slice hands to the next is a type of this
//! crate, and each thing handed on is a `Claim`, which carries its other candidates and its doubts. A slice adds doubts and
//! never drops one; only Settle and Check close one, and write by what. `lost` is the one test for all slices: each doubt that
//! goes in comes out, or is in the list of the closed ones.
//! Provenance: original code, after the plan in issue #301 of this repository. Decision: docs/decisions/301-slices.md.

mod claim;
mod closed;
mod kept;
mod part;
mod places;
mod slice;
mod texts;

pub use claim::{Claim, Margin, Raised, What};
pub use closed::{Closed, Closer, Reason};
pub use kept::{Carries, lost, open};
pub use part::{Body, Deep, Depth, Form, Settled};
pub use places::{Projection, Shows, Span, Tied, View, Views};
pub use slice::Slice;
pub use texts::{Alt, Holds, Kind, Reading, Run, Sort, Text, Unit, UnitSign};

/// A place on the page, in points of 1/72 inch from its top left corner, y down: as in the labels of the made-up sheets.
pub type Point = [f64; 2];

/// A box on the page: left, top, right, bottom, as in the labels of the made-up sheets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

impl Area {
    pub fn of(sides: [f64; 4]) -> Self {
        let [left, top, right, bottom] = sides;
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn holds(&self, p: Point) -> bool {
        self.left <= p[0] && p[0] <= self.right && self.top <= p[1] && p[1] <= self.bottom
    }
}
