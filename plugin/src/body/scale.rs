//! The scale of a view that most of its sizes fit (#301, slice 9). `sure_scale.rs` stops at the first size that does not fit its
//! lines; here that size is named and the others still say the scale, because one wrong number shall not hide how large the part is.
//! Nothing gets a place from this scale without a mark (body.rs).
//! Provenance: original code; plane geometry. The limit is that of docs/decisions/201-assumed.md.

use crate::build::Given;
use crate::build::page::{P, View, near};
use crate::build::true_scale::{Compared, LIMIT, all};
use std::cmp::Ordering;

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
    /// What it says, and what its lines measure, in mm; and by how much that can be off.
    pub says: f64,
    pub lines: f64,
    pub off: f64,
    /// Whether it runs along the paper's x, and its y: both for a round, none when it runs aslant.
    pub along: [bool; 2],
    /// The middles of the views that it can belong to, on the page as it is turned: two when it stands between them.
    pub views: Vec<P>,
}

impl Fit {
    /// So many points along the paper's k in mm, and by how much that can be off: as `sure_scale::Sure::measure`.
    pub fn measure(&self, k: usize, points: f64) -> [f64; 2] {
        let beyond = self.longest[k].map_or(f64::INFINITY, |long| points / long);
        [points * self.by, LIMIT * self.by * (1.0 + beyond)]
    }

    /// Points: the longest size that says so.
    fn long(&self) -> Option<f64> {
        let both = self.longest.iter().flatten().copied();
        both.max_by(f64::total_cmp)
    }

    /// Whether another view is drawn in this scale too.
    fn is_as(&self, other: &Fit) -> bool {
        let slip = |f: &Fit| f.long().map_or(0.0, |long| LIMIT / long);
        near(self.by, other.by, (slip(self) + slip(other)) * self.by)
    }

    /// The same scale for a view in line with this one that has no size of its own: the way that both share is as long in both, so
    /// they are drawn equally large. What is measured with it says "check this" like all that is measured.
    pub fn lent(&self) -> Fit {
        Fit {
            longest: [self.long(); 2],
            ..self.clone()
        }
    }
}

/// mm: by how much a length of so many points can be off in this scale, which a size of `long` points says.
fn slip(points: f64, by: f64, long: f64) -> f64 {
    LIMIT * (1.0 + points / long) * by
}

fn fits(c: &Compared, pivot: &Compared) -> bool {
    let by = pivot.mm / pivot.points;
    near(c.points * by, c.mm, slip(c.points, by, pivot.points))
}

/// `long`: as in `slip`.
fn misfit(v: &View, c: &Compared, by: f64, long: f64) -> Misfit {
    Misfit {
        size: c.given.size,
        says: c.mm,
        lines: c.points * by,
        off: slip(c.points, by, long),
        along: c.along,
        views: vec![[(v.x0 + v.x1) / 2.0, (v.y0 + v.y1) / 2.0]],
    }
}

/// `sizes`: all that the drawing gives, also those for reference.
pub fn fit(v: &View, sizes: &[&Given]) -> Option<Fit> {
    let all = all(v, sizes);
    let count = |pivot: &Compared| all.iter().filter(|c| fits(c, pivot)).count();
    // The longest size says the scale best, among those that most others agree with.
    let pivot = all.iter().max_by(|a, b| {
        (count(a), a.given.one_reading, a.points)
            .partial_cmp(&(count(b), b.given.one_reading, b.points))
            .unwrap_or(Ordering::Equal)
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
    let its = without.iter().map(|c| misfit(v, c, by, pivot.points));
    let mut against: Vec<Misfit> = its.collect();
    against.sort_by_key(|m| m.size);
    against.dedup_by_key(|m| m.size);
    Some(Fit {
        by,
        sure: two && with.len() > without.len(),
        longest: [longest(0), longest(1)],
        against,
    })
}

/// The sizes of all views that do not fit the one scale of the sheet. None when no view proves a scale, or two views prove two:
/// then nobody can say which size is off. A view that proves none by itself is compared with that of the others.
pub fn misfits(views: &[View], sizes: &[&Given]) -> Vec<Misfit> {
    let own: Vec<Option<Fit>> = views.iter().map(|v| fit(v, sizes)).collect();
    let sure = || own.iter().flatten().filter(|f| f.sure);
    let by_long = |a: &&Fit, b: &&Fit| a.long().partial_cmp(&b.long()).unwrap_or(Ordering::Equal);
    let best = sure().max_by(by_long);
    let Some((best, long)) = best.and_then(|f| Some((f, f.long()?))) else {
        return Vec::new();
    };
    if sure().any(|f| !best.is_as(f)) {
        return Vec::new();
    }
    let mut out: Vec<Misfit> = Vec::new();
    for (v, own) in views.iter().zip(&own) {
        match own {
            Some(own) if own.sure => out.extend(own.against.iter().cloned()),
            _ => {
                let its = all(v, sizes);
                let its = its.iter().map(|c| misfit(v, c, best.by, long));
                out.extend(its.filter(|m| !near(m.says, m.lines, m.off)));
            }
        }
    }
    out.sort_by_key(|m| m.size);
    out.dedup_by(|next, one| {
        let is_same = next.size == one.size;
        if is_same {
            one.views.append(&mut next.views);
        }
        is_same
    });
    out
}
