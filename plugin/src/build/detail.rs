//! An enlarged view, such as a detail (#301): it has a scale of its own and never lines up. Made as small as the others, its lines lie on
//! those of the view that it enlarges. There its sizes belong.
//! Provenance: original code; plane geometry.

use super::frame::from_line;
use super::heaps::Heap;
use super::page::{Arc, Line, P, TOUCH, dist};

/// So many of its longest lines are looked at, and the corners of so few of them are laid on corners of the view.
const LOOKED: usize = 12;
const LAID: usize = 4;
/// This share of its lines has to lie on the view. The line where it is cut off has none there.
const SHARE: f64 = 0.7;
/// Points: a line shorter than this on the view lies on many.
const SHORT: f64 = 1.0;

/// Where an enlarged view belongs: each place `p` of it is at `by` times `p` and then `to` on the view.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub by: f64,
    pub to: P,
}

impl Place {
    pub fn at(&self, p: P) -> P {
        [0, 1].map(|k| self.by * p[k] + self.to[k])
    }
}

/// Whether some lines run in two ways: those of one way alone fit at many places.
fn in_two_ways(lines: &[Line]) -> bool {
    let way = |(a, b): &Line| [b[0] - a[0], b[1] - a[1]];
    let Some(first) = lines.first().map(way) else {
        return false;
    };
    lines.iter().map(way).any(|w| {
        let area = first[0] * w[1] - first[1] * w[0];
        area.abs() > 0.1 * first[0].hypot(first[1]) * w[0].hypot(w[1])
    })
}

/// Where the lines of `detail`, made `by` times as large, lie on those of `view`, and which share of them does. None when too few do.
pub fn place_of(detail: &Heap, by: f64, view: &Heap) -> Option<(Place, f64)> {
    let mut mine = detail.lines.clone();
    mine.retain(|l| by * dist(l.0, l.1) > SHORT);
    mine.sort_by(|a, b| dist(b.0, b.1).total_cmp(&dist(a.0, a.1)));
    mine.truncate(LOOKED);
    if mine.len() < 3 {
        return None;
    }
    let rounds = view.arcs.iter().flat_map(Arc::pieces);
    let edges: Vec<Line> = view.lines.iter().copied().chain(rounds).collect();
    let whole: f64 = mine.iter().map(|l| dist(l.0, l.1)).sum();
    let share = |place: &Place| {
        let on = |p: P, l: &Line| from_line(place.at(p), *l) < TOUCH;
        let lies = |l: &&Line| edges.iter().any(|e| on(l.0, e) && on(l.1, e));
        let found: Vec<Line> = mine.iter().filter(lies).copied().collect();
        let long: f64 = found.iter().map(|l| dist(l.0, l.1)).sum();
        if in_two_ways(&found) {
            long / whole
        } else {
            0.0
        }
    };
    let corners = |l: &Line| [l.0, l.1];
    let spots: Vec<P> = view.lines.iter().flat_map(corners).collect();
    let laid = mine.iter().take(LAID).flat_map(corners);
    let places = laid.flat_map(|p| {
        let to = move |q: &P| [q[0] - by * p[0], q[1] - by * p[1]];
        spots.iter().map(move |q| Place { by, to: to(q) })
    });
    let mut best: Option<(Place, f64)> = None;
    for place in places {
        let its = share(&place);
        if its >= SHARE && best.is_none_or(|b| its > b.1 + 1e-6) {
            best = Some((place, its));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heap(lines: &[[f64; 4]]) -> Heap {
        let lines: Vec<Line> = lines
            .iter()
            .map(|l| ([l[0], l[1]], [l[2], l[3]]))
            .collect();
        let spots: Vec<P> = lines.iter().flat_map(|l| [l.0, l.1]).collect();
        Heap {
            bounds: super::super::page::bounds(&spots),
            lines,
            arcs: Vec::new(),
        }
    }

    /// A bar of 200 x 40 points with a slot of 20 x 12 in its top, 60 points from its left end.
    fn bar() -> Heap {
        heap(&[
            [100.0, 100.0, 160.0, 100.0],
            [160.0, 100.0, 160.0, 112.0],
            [160.0, 112.0, 180.0, 112.0],
            [180.0, 112.0, 180.0, 100.0],
            [180.0, 100.0, 300.0, 100.0],
            [300.0, 100.0, 300.0, 140.0],
            [300.0, 140.0, 100.0, 140.0],
            [100.0, 140.0, 100.0, 100.0],
        ])
    }

    /// Its slot, `n` times as large, somewhere else on the sheet, with the slanted line where it is cut off.
    fn slot(n: f64) -> Heap {
        let at = |x: f64, y: f64| [400.0 + n * x, 300.0 + n * y];
        let line = |a: P, b: P| [a[0], a[1], b[0], b[1]];
        heap(&[
            line(at(-10.0, 0.0), at(0.0, 0.0)),
            line(at(0.0, 0.0), at(0.0, 12.0)),
            line(at(0.0, 12.0), at(20.0, 12.0)),
            line(at(20.0, 12.0), at(20.0, 0.0)),
            line(at(20.0, 0.0), at(30.0, 0.0)),
            line(at(-10.0, 0.0), at(-7.0, 9.0)),
        ])
    }

    #[test]
    fn a_detail_finds_its_place_on_the_view() {
        for n in [2.0, 2.5, 4.0] {
            let (place, _) = place_of(&slot(n), 1.0 / n, &bar()).expect("a place");
            let p = place.at([400.0, 300.0 + 12.0 * n]);
            assert!(dist(p, [160.0, 112.0]) < 0.01, "{n}: {p:?}");
        }
    }

    #[test]
    fn in_another_scale_it_has_no_place() {
        assert!(place_of(&slot(4.0), 0.5, &bar()).is_none());
        let plain = heap(&[
            [100.0, 100.0, 300.0, 100.0],
            [300.0, 100.0, 300.0, 140.0],
            [300.0, 140.0, 100.0, 140.0],
            [100.0, 140.0, 100.0, 100.0],
        ]);
        assert!(place_of(&slot(4.0), 0.25, &plain).is_none());
    }
}
