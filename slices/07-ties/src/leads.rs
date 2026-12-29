//! Slice 6, the leaders: one arrow on a round names that round and each round on the same middle; one arrow elsewhere names
//! the point where it ends. The line behind the arrow is followed over its bends to its free end, where the words stand.
//! Also the lines that lead from a dimension line to words on a shelf.
//! Provenance: original code. That a leader to a counterbore names the hole in it too is from
//! `reader/src/sizes/witness/mod.rs` (`Span::others`) on the branch `issue-301-ties` of this repository.

use crate::drawn::{Drawn, Line, Pen};
use crate::geometry::{cross, distance, dot, from_piece, minus, unit};
use crate::places::{Marked, NEAR, Place, Way, view_of};
use pdf2sc_sheet::{Point, Shows, Span, View};

/// A leader has no more bends than this.
const BENDS: usize = 6;

/// The free end of the line that begins with the line `first` at `from`: over each bend to where no thin line goes on.
fn free_end(drawn: &Drawn, first: usize, from: Point) -> Point {
    let far_end = |l: &Line, p: Point| {
        if distance(l.from, p) > distance(l.to, p) {
            l.from
        } else {
            l.to
        }
    };
    let mut been = vec![first];
    let mut at = far_end(&drawn.lines[first], from);
    for _ in 0..BENDS {
        let next = drawn.lines.iter().enumerate().find(|(i, l)| {
            l.pen == Pen::Thin
                && !been.contains(i)
                && (distance(l.from, at) <= NEAR || distance(l.to, at) <= NEAR)
        });
        let Some((i, l)) = next else { break };
        been.push(i);
        at = far_end(l, at);
    }
    at
}

/// The places of the arrows that are no end of a dimension line. `used`: those that are.
pub fn leaders(drawn: &Drawn, all: &[Marked], used: &[bool], views: &[View]) -> Vec<Place> {
    let mut out: Vec<Place> = Vec::new();
    let mut lead = 0;
    for (m, _) in all.iter().zip(used).filter(|(_, u)| !**u) {
        let Some(shaft) = m.shaft else {
            continue;
        };
        let tip = m.end.at;
        let arm = free_end(drawn, shaft, tip);
        let touched = drawn.rounds.iter().find(|r| {
            let far = distance(tip, r.middle);
            r.radius > 4.0 && ((far - r.radius).abs() <= 1.0 || far <= 1.0)
        });
        let place = |shows: Shows, at: Point, touched: bool| Place {
            span: Span {
                view: view_of(views, at),
                from: tip,
                to: tip,
                shows,
            },
            tips: [tip, tip],
            way: Way::Leader,
            arms: vec![arm],
            lead: Some(lead),
            touched,
        };
        match touched {
            Some(first) => {
                let mut radii: Vec<f64> = Vec::new();
                for r in &drawn.rounds {
                    let is_new = radii.iter().all(|o| (o - r.radius).abs() > NEAR);
                    if distance(r.middle, first.middle) <= NEAR && r.radius > 0.5 && is_new {
                        radii.push(r.radius);
                    }
                }
                radii.sort_by(f64::total_cmp);
                for radius in radii {
                    let shows = Shows::Round {
                        middle: first.middle,
                        radius,
                    };
                    // An arrow at the middle means each round there; one at a round means that one.
                    let far = distance(tip, first.middle);
                    let touched = far <= 1.0 || (far - radius).abs() <= 1.0;
                    out.push(place(shows, first.middle, touched));
                }
            }
            None => out.push(place(Shows::Length, tip, true)),
        }
        lead += 1;
    }
    out
}

/// Gives each place between two tips the lines that lead from its dimension line to words on a shelf: a thin line that
/// begins on the dimension line, away from its ends, and goes another way.
pub fn shelves(drawn: &Drawn, places: &mut [Place]) {
    for place in places.iter_mut().filter(|p| p.way != Way::Leader) {
        let [a, b] = place.tips;
        let (Some(u), far) = (unit(minus(b, a)), distance(a, b)) else {
            continue;
        };
        for (i, l) in drawn.lines.iter().enumerate() {
            if l.pen != Pen::Thin {
                continue;
            }
            for (near, other) in [(l.from, l.to), (l.to, l.from)] {
                let t = dot(minus(near, a), u);
                let on = from_piece(near, a, b) <= NEAR && t > 0.15 * far && t < 0.85 * far;
                let aside = unit(minus(other, near)).is_some_and(|w| cross(w, u).abs() > 0.3);
                if on && aside {
                    place.arms.push(free_end(drawn, i, near));
                }
            }
        }
    }
}
