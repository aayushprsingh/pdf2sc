//! Both ways through one drawing, compared (#301). Where they give the same part, it is the old one, as before. Where they give
//! different parts, the person gets the old one with a mark that says so: never one of two in silence. Where only the old way
//! gives a part, it is taken with its marks, and with one more when the new outline says another outer size. Where only the new
//! way gives a part, it is taken with its marks and with the reason of the old way, which is a doubt too.
//! Provenance: original code; two solids are compared by the places that are inside of them.

use super::New;
use crate::part::Why;
use crate::solid::{P3, Solid};
use crate::tried::Tried;
use crate::words::plain;

/// Places along each edge of the box at which two solids are compared.
const LOOKS: usize = 14;
/// mm, and a share of the length: two boxes are as large.
const SAME: f64 = 0.05;
/// The share of the places that may differ: an edge that lies just on a place.
const OFF: f64 = 0.004;

/// What the comparison found.
#[derive(Clone, Debug, PartialEq)]
pub enum Agree {
    /// Both give the same part.
    Same,
    /// They give different parts: what differs.
    Differ(String),
    /// Only the old way gives a part. With what the new outline says against it, when it says something.
    OnlyOld(Option<String>),
    OnlyNew,
    Neither,
}

fn long(solid: &Solid) -> [f64; 3] {
    let [low, high] = solid.ends;
    [0, 1, 2].map(|k| high[k] - low[k])
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= SAME + 1e-3 * a.abs().max(b.abs())
}

/// The 24 ways to set a part down: which edge of the other part each edge is, and whether it runs the other way. No mirror.
fn turns() -> Vec<([usize; 3], [bool; 3])> {
    let orders = [
        ([0, 1, 2], true),
        ([1, 2, 0], true),
        ([2, 0, 1], true),
        ([0, 2, 1], false),
        ([2, 1, 0], false),
        ([1, 0, 2], false),
    ];
    let mut out = Vec::new();
    for (order, even) in orders {
        for bits in 0..8u8 {
            let flips = [bits & 1 != 0, bits & 2 != 0, bits & 4 != 0];
            let count = flips.iter().filter(|f| **f).count();
            if (count % 2 == 0) == even {
                out.push((order, flips));
            }
        }
    }
    out
}

/// Are the same places inside of both, when `b` is set down this way?
fn fits(a: &Solid, b: &Solid, order: [usize; 3], flips: [bool; 3]) -> bool {
    let (la, lb) = (long(a), long(b));
    if !(0..3).all(|k| near(la[k], lb[order[k]])) {
        return false;
    }
    let n = LOOKS;
    let mut off = 0usize;
    let most = (OFF * (n * n * n) as f64) as usize;
    for i in 0..n * n * n {
        // Not in the middle of a cell: holes and steps like to lie on round numbers.
        let share = [i % n, i / n % n, i / (n * n)].map(|c| (c as f64 + 0.37) / n as f64);
        let mut p: P3 = [0.0; 3];
        let mut q: P3 = [0.0; 3];
        for k in 0..3 {
            p[k] = a.ends[0][k] + share[k] * la[k];
            let at = if flips[k] { 1.0 - share[k] } else { share[k] };
            q[order[k]] = b.ends[0][order[k]] + at * lb[order[k]];
        }
        if a.has(p) != b.has(q) {
            off += 1;
            if off > most {
                return false;
            }
        }
    }
    true
}

/// Whether two solids are one part, however it stands. A mirror image is another part.
pub fn alike(a: &Solid, b: &Solid) -> bool {
    turns()
        .into_iter()
        .any(|(order, flips)| fits(a, b, order, flips))
}

fn sorted(mut l: [f64; 3]) -> [f64; 3] {
    l.sort_by(f64::total_cmp);
    l
}

/// The part that both ways give together, and what the comparison found. A mark goes into the part's own list, so that the
/// design says CHECK and the report has the row.
pub fn both(old: Result<Tried, Why>, new: New) -> (Result<Tried, Why>, Agree) {
    let outer = new.outer;
    match (old, new.part) {
        (Ok(mut old), Ok(new)) => {
            if alike(&old.built.solid, &new.built.solid) {
                return (Ok(old), Agree::Same);
            }
            let how = format!("{} by one, {} by the other", old.measures(), new.measures());
            old.guesses.join.push(format!(
                "Two ways of reading this sheet give different parts: {how}. Check this part against the drawing."
            ));
            (Ok(old), Agree::Differ(how))
        }
        (Ok(mut old), Err(_)) => {
            let its = sorted(long(&old.built.solid));
            let other = outer
                .map(sorted)
                .filter(|o| !(0..3).all(|k| near(its[k], o[k])));
            let says = other.map(|o| {
                let o = o.map(|n| format!("{n:.3}"));
                format!("{} x {} x {} mm", o[0], o[1], o[2])
            });
            if let Some(says) = &says {
                old.guesses.join.push(format!(
                    "The outer size of this part is not what the sizes at its views say: they say {says}. Check it against the drawing."
                ));
            }
            (Ok(old), Agree::OnlyOld(says))
        }
        (Err(why), Ok(mut new)) => {
            let reason = plain(&why.rule).0;
            new.guesses.join.insert(
                0,
                format!("Only one of two ways of reading this sheet gives a part. The other says: {reason}. Check this part against the drawing."),
            );
            (Ok(new), Agree::OnlyNew)
        }
        (Err(why), Err(_)) => (Err(why), Agree::Neither),
    }
}
