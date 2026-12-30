//! A slot with round ends (#301): two equal half circles that open towards each other, and the two straight sides between them. It is
//! as wide as each of its ends, so its width says their radius, or the radius of one end says all the rest of it. A length can go to
//! the outermost point of an end, where no line stands.
//! Provenance: original code; plane geometry.

use super::Given;
use super::num::Num;
use super::page::{Arc, View, near};
use super::places::{Round, Solver};
use super::unplaced::EQUAL;
use super::windows::covered;
use crate::file::Kind;
use std::f64::consts::PI;

/// Radians: how far a half circle may be from half a turn.
const HALF: f64 = 0.02;
/// Points: two places that are one, and the place of a size.
const SAME: f64 = 0.3;
const SPOT: f64 = 0.4;

pub struct Slot {
    /// Its two ends, from the left to the right or from above to below.
    pub ends: [Arc; 2],
    /// The paper's way across it: 1 for a slot that lies level.
    pub k: usize,
}

impl Slot {
    fn has(&self, id: usize) -> bool {
        self.ends.iter().any(|e| e.id == id)
    }

    /// Whether these two arcs are its two ends.
    pub fn joins(&self, a: usize, b: usize) -> bool {
        a != b && self.has(a) && self.has(b)
    }

    /// Where its straight sides are along the paper's k.
    fn sides(&self) -> [f64; 2] {
        let (at, r) = (self.ends[0].centre[self.k], self.ends[0].radius);
        [at - r, at + r]
    }

    /// Where it begins and ends along the other way.
    fn tips(&self) -> [f64; 2] {
        let [a, b] = &self.ends;
        let j = 1 - self.k;
        [a.centre[j] - a.radius, b.centre[j] + b.radius]
    }
}

fn slot(v: &View, a: &Arc, b: &Arc) -> Option<Slot> {
    let level = |k: &usize| near(a.centre[*k], b.centre[*k], SAME);
    let k = (0..2).find(level).filter(|k| !level(&(1 - k)))?;
    let j = 1 - k;
    let ends = if a.centre[j] < b.centre[j] {
        [*a, *b]
    } else {
        [*b, *a]
    };
    let slot = Slot { ends, k };
    // Each end turns away from the other one.
    let mut tips = slot.ends.iter().zip(slot.tips());
    let turned = tips.all(|(c, tip)| near(c.at(c.sweep / 2.0)[j], tip, SAME));
    let [from, to] = slot.ends.map(|e| e.centre[j]);
    let sides = slot.sides();
    let mut sides = sides.iter().map(|s| covered(&v.lines, k, *s, from, to));
    (turned && near(a.radius, b.radius, EQUAL) && sides.all(|s| s)).then_some(slot)
}

/// The slots of a view, and the parts of it that look like one, such as the outline of a link.
pub fn slots(v: &View) -> Vec<Slot> {
    let half: Vec<&Arc> = v.arcs.iter().filter(|a| near(a.sweep, PI, HALF)).collect();
    let pairs = half.iter().enumerate();
    let pairs = pairs.flat_map(|(i, a)| half[i + 1..].iter().map(move |b| (a, b)));
    pairs.filter_map(|(a, b)| slot(v, a, b)).collect()
}

/// Whether a slot of this view begins or ends at this place along the paper's k.
pub fn ends_at(v: &View, k: usize, value: f64) -> bool {
    let along = slots(v).into_iter().filter(|s| s.k != k);
    along.flat_map(|s| s.tips()).any(|t| near(t, value, SPOT))
}

/// Whether a text only says that the end of a slot is a half circle, which its lines show.
pub fn is_full_round(text: &str) -> bool {
    let words = text.to_uppercase().replace(['.', '(', ')'], " ");
    let mut words: Vec<&str> = words.split_whitespace().collect();
    if words.first().is_some_and(|w| ["2X", "4X"].contains(w)) {
        words.remove(0);
    }
    matches!(words[..], ["FULL", "R" | "RAD" | "RADIUS"])
}

impl Solver<'_> {
    /// The two ends of a length: the axis that it runs along, and where on it.
    fn runs_from(&self, s: &Given) -> Option<(usize, [f64; 2])> {
        let (Kind::Length, &[p, q]) = (s.kind, s.points.as_slice()) else {
            return None;
        };
        let level = |k: &usize| near(p[1 - k], q[1 - k], SAME);
        let k = (0..2).find(level)?;
        let view = self.view_of(p, q, k)?;
        let (axis, a) = self.on(view, k, p[k]);
        Some((axis, [a, self.on(view, k, q[k]).1]))
    }

    /// The number of the size that says how wide a slot is, in whichever view.
    fn width(&self, view: usize, slot: &Slot) -> Option<usize> {
        let [(axis, a), (_, b)] = slot.sides().map(|s| self.on(view, slot.k, s));
        let is = |s: &Given| {
            self.runs_from(s).is_some_and(|(its, [p, q])| {
                let ends = |p: f64, q: f64| near(p, a, SPOT) && near(q, b, SPOT);
                its == axis && (ends(p, q) || ends(q, p))
            })
        };
        self.sizes.iter().position(is)
    }

    /// The rounds of the slots whose ends have no size of their own and whose width has one, taken out of `open`. A width that
    /// counts for so many is also that of the other equal slots.
    pub fn round_ends(&self, view: usize, v: &View, open: &mut Vec<Arc>) -> Vec<Round> {
        let all = slots(v);
        let is_open = |s: &&Slot| s.ends.iter().all(|e| open.iter().any(|o| o.id == e.id));
        let mut out = Vec::new();
        for slot in all.iter().filter(is_open) {
            let like =
                |s: &&Slot| s.k == slot.k && near(s.ends[0].radius, slot.ends[0].radius, EQUAL);
            let equal: Vec<&Slot> = all.iter().filter(like).collect();
            let counts = |i: &usize| self.sizes[*i].count as usize == equal.len();
            let mut others = equal.iter().filter_map(|s| self.width(view, s));
            let own = self.width(view, slot).or_else(|| others.find(counts));
            let Some(given) = own else { continue };
            out.extend(slot.ends.map(|arc| Round {
                arc,
                radius: self.sizes[given].num().times(0.5),
                given,
            }));
        }
        open.retain(|o| !out.iter().any(|r: &Round| r.arc.id == o.id));
        out
    }

    /// A size that goes to where a slot begins or ends: from there it is one radius to the middle of its round.
    pub fn slot_tips(&mut self, view: usize) {
        for slot in slots(&self.views[view]) {
            for (end, tip) in slot.ends.iter().zip(slot.tips()) {
                let j = 1 - slot.k;
                let (axis, tip) = self.on(view, j, tip);
                let (_, middle) = self.on(view, j, end.centre[j]);
                let is = |s: &Given| {
                    let its = self.runs_from(s).filter(|(its, _)| *its == axis);
                    its.is_some_and(|(_, ends)| ends.iter().any(|e| near(*e, tip, SPOT)))
                };
                let round = |(n, r): &&(usize, Round)| *n == view && r.arc.id == end.id;
                let radius: Option<Num> = self.radii.iter().find(round).map(|r| r.1.radius.clone());
                if let Some(radius) = radius.filter(|_| self.sizes.iter().any(is)) {
                    self.step(axis, tip, middle, radius.times((middle - tip).signum()));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_r_says_nothing_but_that_the_end_is_round() {
        for text in ["FULL R", "2X FULL R", "Full Rad.", "(FULL RADIUS)"] {
            assert!(is_full_round(text), "{text}");
        }
        for text in ["R", "FULL", "FULL R 7", "3X FULL R BOTH SIDES"] {
            assert!(!is_full_round(text), "{text}");
        }
    }
}
