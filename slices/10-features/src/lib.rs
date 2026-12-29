//! Slice 10 of the way from a drawing to a part (#317): which holes, steps, slots, grooves and rings the body gets, and where.
//! A feature is a flat shape in one view, pushed through the body along the line of sight of that view; the other views must
//! then show a box, and the lines on it are the witnesses of the feature. Numbers place it, lines witness it; what no number
//! reaches is taken from the drawing and says so; the lines that nothing explains are named.
//! Its input is what the slices before hand on, as the types of the crate `sheet`; nothing here reads a file.
//! Provenance: original code and our own thinking. Decision: docs/decisions/317-features-slice.md.

mod build;
mod doubt;
mod draft;
mod drawn;
mod explain;
mod feature;
mod frame;
mod nodes;
mod rest;
mod roles;
mod shapes;
mod sizes;
mod sort;
mod walls;
mod words;

pub use doubt::Doubt;
pub use drawn::{Arc, Dash, Drawn, Line, MOST};
pub use feature::{Feature, Features, Left, Pattern, Rest, Role, Seen, Shape};
pub use frame::{Frame, Look, NEAR};
pub use words::{Mouth, Row, Thread, rows};

use pdf2sc_sheet::{Body, Carries, Claim, Reading, Settled, Slice, Span, Tied, Views, lost, open};

/// What the slices before hand on, each as it is: their doubts stay on their claims and are handed on from here.
pub struct Sheet<'a, D> {
    /// Slice 1: the lines of the page.
    pub drawn: &'a Drawn,
    /// Slice 5.
    pub views: &'a Views<D>,
    /// Slice 4.
    pub readings: &'a [Claim<Reading, D>],
    /// Slice 6.
    pub spans: &'a [Claim<Span, D>],
    /// Slice 7.
    pub ties: &'a [Claim<Tied, D>],
    /// Slice 8.
    pub settled: &'a Settled<D>,
    /// Slice 9.
    pub body: &'a Body<D>,
}

impl<D> Carries<D> for Sheet<'_, D> {
    fn doubts_into<'a>(&'a self, all: &mut Vec<&'a pdf2sc_sheet::Raised<D>>) {
        self.views.doubts_into(all);
        self.readings.doubts_into(all);
        self.spans.doubts_into(all);
        self.ties.doubts_into(all);
        self.settled.doubts_into(all);
        self.body.doubts_into(all);
    }
}

/// The features of the body. It never fails: what cannot be read is a doubt of the rest, and each doubt that came in goes out.
pub fn features<D: Clone + PartialEq + From<Doubt>>(sheet: &Sheet<D>) -> Features<D> {
    let mut out = build::build(sheet);
    // No doubt gets lost: what no feature took over is handed on with the rest.
    let gone: Vec<_> = lost(&open(sheet), &open(&out), &[])
        .into_iter()
        .cloned()
        .collect();
    out.rest.inherit(gone);
    out
}

/// The slice that raises the doubts of this crate.
pub const SLICE: Slice = Slice::Features;
