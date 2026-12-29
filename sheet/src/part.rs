//! What the slices of the part hand on: the reading of the whole sheet that was settled (8), the outer body (9) and the depths
//! (10b). The steps that build the part (10) stay `build::plan::Plan` of the plugin until that slice gets its seam; the verdict
//! of the check (11) and the report (12) get theirs with their slices.
//! Provenance: original code. `Body` has the fewest facts of an outer body: a form and at most three lengths.

use crate::claim::{Claim, Raised};
use crate::kept::Carries;
use crate::places::Projection;
use crate::texts::Unit;

/// Slice 8: the one reading of the whole sheet that most ties fit. Each part of it is a claim: a second answer that fits as
/// well is among its others, with a narrow margin, and that is a question.
#[derive(Clone, Debug, PartialEq)]
pub struct Settled<D> {
    pub unit: Claim<Unit, D>,
    pub projection: Claim<Projection, D>,
    /// For each view of slice 5: how many units of the sheet one point of the page is. None: nothing says it.
    pub scales: Vec<Claim<Option<f64>, D>>,
}

impl<D> Carries<D> for Settled<D> {
    fn doubts_into<'a>(&'a self, all: &mut Vec<&'a Raised<D>>) {
        self.unit.doubts_into(all);
        self.projection.doubts_into(all);
        self.scales.doubts_into(all);
    }
}

/// What kind of part it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Turned once around an axis.
    Turned,
    /// A block, a bracket, a stepped block.
    Prismatic,
    /// One outline and a thickness.
    Flat,
}

/// Slice 9: the kind of part and how large it is outside, in mm. No hole and no step: they are the next slice's, which may
/// not change the outside.
#[derive(Clone, Debug, PartialEq)]
pub struct Body<D> {
    pub form: Claim<Form, D>,
    /// Each from the outermost edge of a view to its other one. A turned part has its length first, then its diameter twice.
    /// None: open, and a doubt says why.
    pub long: [Claim<Option<f64>, D>; 3],
}

impl<D> Carries<D> for Body<D> {
    fn doubts_into<'a>(&'a self, all: &mut Vec<&'a Raised<D>>) {
        self.form.doubts_into(all);
        self.long.as_slice().doubts_into(all);
    }
}

/// How far a hole or a step goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Deep {
    Through,
    /// In mm.
    To(f64),
}

/// Slice 10b: how deep one feature is. That nothing is said about it is never a reason to take `Through`.
#[derive(Clone, Debug, PartialEq)]
pub struct Depth {
    /// The feature of slice 10, by its number.
    pub feature: usize,
    /// None: open, and a doubt says why.
    pub deep: Option<Deep>,
    /// Another view shows it: walls, a floor, dashed lines.
    pub by_view: bool,
    /// Words say it: THRU, DEEP, a note for all holes, a thickness that the person typed.
    pub by_words: bool,
}
