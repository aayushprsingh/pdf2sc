//! The scale of a view that most of its sizes fit (#301, slice 9). `sure_scale.rs` stops at the first size that does not fit its
//! lines; here that size is named and the others still say the scale, because one wrong number shall not hide how large the part is.
//! Nothing gets a place from this scale without a mark (body.rs).
//! Provenance: original code; plane geometry. The limit is that of docs/decisions/201-assumed.md.

use crate::build::Given;
use crate::build::page::{View, near};
use crate::build::true_scale::{Compared, LIMIT, all};

/// What the sizes of a view say about its scale.
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    /// How many mm of the part a point of the page is.
    pub by: f64,
    /// Two sizes of different length or more agree, each of them can be read in one way only, and they are more than those against.
    pub sure: bool,
    /// Points: the longest size that says so along the paper's x, and along its y.
    longest: [Option<f64>; 2],
    /// The sizes that are not drawn in this scale.
    pub against: Vec<Misfit>,
}

/// A size whose lines are not as long as its number says, in the scale that the other sizes of its view prove.
#[derive(Clone, Debug, PartialEq)]
pub struct Misfit {
    /// Its number in the file.
    pub size: usize,
    /// What it says, and what its lines measure, in mm.
    pub says: f64,
    pub lines: f64,
}

impl Fit {
    /// So many points along the paper's k in mm, and by how much that can be off: as `sure_scale::Sure::measure`.
    pub fn measure(&self, k: usize, points: f64) -> [f64; 2] {
        let beyond = self.longest[k].map_or(f64::INFINITY, |long| points / long);
        [points * self.by, LIMIT * self.by * (1.0 + beyond)]
    }

    /// The same scale for a view in line with this one that has no size of its own: the way that both share is as long in both, so
    /// they are drawn equally large. What is measured with it says "check this" like all that is measured.
    pub fn lent(&self) -> Fit {
        let longest = self
            .longest
            .iter()
            .flatten()
            .copied()
            .max_by(f64::total_cmp);
        Fit {
            longest: [longest; 2],
            ..self.clone()
        }
    }
}

fn fits(c: &Compared, pivot: &Compared) -> bool {
    let by = pivot.mm / pivot.points;
    let slip = LIMIT * (1.0 + c.points / pivot.points);
    near(c.points * by, c.mm, slip * by)
}

/// `sizes`: all that the drawing gives, also those for reference.
pub fn fit(v: &View, sizes: &[&Given]) -> Option<Fit> {
    let all = all(v, sizes);
    let count = |pivot: &Compared| all.iter().filter(|c| fits(c, pivot)).count();
    // The longest size says the scale best, among those that most others agree with.
    let pivot = all.iter().max_by(|a, b| {
        (count(a), a.given.one_reading, a.points)
            .partial_cmp(&(count(b), b.given.one_reading, b.points))
            .unwrap_or(std::cmp::Ordering::Equal)
    })?;
    let (with, without): (Vec<&Compared>, Vec<&Compared>) =
        all.iter().partition(|c| fits(c, pivot));
    let witnesses = || with.iter().filter(|c| c.given.one_reading);
    let first = witnesses().next();
    // Two sizes that are as long agree in any scale.
    let two = first.is_some_and(|f| witnesses().any(|c| !near(c.points, f.points, 1.0)));
    let longest = |k: usize| {
        let along = witnesses().filter(|c| c.along[k]).map(|c| c.points);
        along.max_by(f64::total_cmp)
    };
    let by = pivot.mm / pivot.points;
    let misfit = |c: &&Compared| Misfit {
        size: c.given.size,
        says: c.mm,
        lines: c.points * by,
    };
    let mut against: Vec<Misfit> = without.iter().map(misfit).collect();
    against.sort_by_key(|m| m.size);
    against.dedup_by_key(|m| m.size);
    Some(Fit {
        by,
        sure: two && with.len() > without.len(),
        longest: [longest(0), longest(1)],
        against,
    })
}
