//! Arrow heads that are drawn as three lines on a sheet with one width of line (#301): each closes a shape and touches the edge that
//! it points at, so it was taken for a piece of the view, and the view was wider than it is and in line with no other one.
//! Provenance: original code; plane geometry, and the usual form of an arrow head: long, narrow, and with its line behind it.

use super::frame::from_line;
use super::page::{Group, Line, P, dist};
use super::work;

/// Points: a head is so long.
const LONG: [f64; 2] = [2.0, 14.0];
/// Its base is so wide, as a share of its length. The point of a drill, of 118 degrees, is much wider.
const WIDE: [f64; 2] = [0.08, 0.7];
/// Points: two ends at one place.
const SAME: f64 = 0.3;
/// The line behind a head may go aside by this share of its length, when it starts at a corner of the head.
const TURN: f64 = 0.2;
/// Points: what makes a head of two lines has an end this near to its tip: the line across its base, and the line behind it, which
/// begins at 1.2 times its length at most and beside it by half of its base.
const REACH: f64 = 18.0;
/// More looks at a line near a tip than this, and the sheet is a pattern. No sheet of the tests takes a twentieth of it.
const LOOKS: usize = 10_000_000;

struct Head {
    tip: P,
    /// The other two corners.
    base: [P; 2],
}

impl Head {
    /// The way from the tip to the middle of its base, and how long that is.
    fn axis(&self) -> (P, f64) {
        let [p, q] = self.base;
        let foot = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
        let long = dist(self.tip, foot);
        let way = [0, 1].map(|k| (foot[k] - self.tip[k]) / long);
        (way, long)
    }

    /// Whether a line goes on behind it, away from the tip: the line of a size or of a note. Programs draw it from the tip, from the
    /// base or from one corner of the base. `starts`: only the last two.
    fn has_line(&self, (a, b): Line, starts: bool) -> bool {
        work::compared(1);
        let (way, long) = self.axis();
        let at = |p: P| [p[0] - self.tip[0], p[1] - self.tip[1]];
        let along = |p: P| at(p)[0] * way[0] + at(p)[1] * way[1];
        let beside = |p: P| (at(p)[0] * way[1] - at(p)[1] * way[0]).abs();
        let (near, far) = if along(a) < along(b) { (a, b) } else { (b, a) };
        let [p, q] = self.base;
        beside(near) < dist(p, q) / 2.0 + SAME
            && (-SAME..1.2 * long).contains(&along(near))
            && along(far) > 1.5 * long
            && beside(far) - beside(near) < TURN * (along(far) - along(near))
            && (!starts || from_line(near, (p, q)) < SAME)
    }

    /// Whether a line lies in it: one of its sides, once or more often, or a stroke that fills it.
    fn holds(&self, l: Line) -> bool {
        let [p, q] = self.base;
        let sides = [(self.tip, p), (p, q), (q, self.tip)];
        let area = |a: P, b: P, c: P| {
            ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs()
        };
        let inside = |e: P| {
            let parts: f64 = sides.iter().map(|s| area(s.0, s.1, e)).sum();
            parts < 1.001 * area(self.tip, p, q) || sides.iter().any(|s| from_line(e, *s) < SAME)
        };
        inside(l.0) && inside(l.1)
    }
}

/// The two lines as the sides of a head, when they have its form.
fn head(one: Line, other: Line) -> Option<Head> {
    let ends = |l: Line| [(l.0, l.1), (l.1, l.0)];
    let pairs = ends(one).into_iter();
    let mut pairs = pairs.flat_map(|a| ends(other).map(|b| (a, b)));
    let ((tip, p), (_, q)) = pairs.find(|(a, b)| dist(a.0, b.0) < SAME)?;
    let (a, b, wide) = (dist(tip, p), dist(tip, q), dist(p, q));
    let long = (a + b) / 2.0;
    let is = (a - b).abs() < 0.15 * long
        && (LONG[0]..LONG[1]).contains(&long)
        && (WIDE[0] * long..WIDE[1] * long).contains(&wide);
    is.then_some(Head { tip, base: [p, q] })
}

/// Takes the lines of all arrow heads out of a group. One is only a head when its own line goes on behind it: a slot that ends in a
/// point has no such line. A filled head can be a fan of strokes from the tip, without a line across its base. The line behind it goes
/// too: with two extension lines it would close a shape at the side of the view. None when the lines are a pattern that takes too many
/// looks: then nothing is taken.
pub fn take(group: &mut Group) -> Option<Vec<Line>> {
    let short = |l: &&Line| dist(l.0, l.1) < 1.1 * LONG[1];
    let all: Vec<Line> = group.lines.iter().filter(short).copied().collect();
    let mut heads: Vec<Head> = Vec::new();
    let mut looks = 0;
    for (i, one) in all.iter().enumerate() {
        // The tip is an end of this line.
        let is_near = |l: &&Line| {
            let at = |p: P| dist(p, one.0).min(dist(p, one.1)) < REACH;
            at(l.0) || at(l.1)
        };
        let mut around: Option<Vec<Line>> = None;
        for other in &all[i + 1..] {
            let Some(it) = head(*one, *other) else {
                continue;
            };
            let around = around.get_or_insert_with(|| {
                let lines = group.lines.iter();
                lines.filter(is_near).copied().collect()
            });
            looks += heads.len() + around.len();
            if looks > LOOKS {
                return None;
            }
            let known = |h: &Head| dist(h.tip, it.tip) < SAME && h.holds(*one) && h.holds(*other);
            if heads.iter().any(known) {
                continue;
            }
            let base = |l: &Line| {
                let [p, q] = it.base;
                let is = |a: P, b: P| dist(l.0, a) < SAME && dist(l.1, b) < SAME;
                is(p, q) || is(q, p)
            };
            let is_open = !around.iter().any(base);
            if around.iter().any(|l| it.has_line(*l, is_open)) {
                heads.push(it);
            }
        }
    }
    let its = |l: Line| heads.iter().any(|h| h.holds(l) || h.has_line(l, false));
    let (gone, kept) = group.lines.iter().partition(|l| its(**l));
    group.lines = kept;
    Some(gone)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A head of 7 x 2 points whose tip is at (100, 50), with its line to the right, `behind` points long.
    fn arrow(behind: f64) -> Group {
        let (tip, p, q) = ([100.0, 50.0], [107.0, 49.0], [107.0, 51.0]);
        let mut lines = vec![(tip, p), (p, q), (q, tip), (tip, q)];
        lines.push(([100.0, 20.0], [100.0, 90.0]));
        lines.push(([107.0, 50.0], [107.0 + behind, 50.0]));
        Group {
            lines,
            ..Group::default()
        }
    }

    #[test]
    fn a_head_goes_with_its_line_and_the_edge_stays() {
        let mut all = arrow(30.0);
        assert_eq!(take(&mut all).unwrap().len(), 5);
        assert_eq!(all.lines, [([100.0, 20.0], [100.0, 90.0])]);
    }

    #[test]
    fn a_small_point_without_a_line_behind_it_is_an_edge() {
        let mut all = arrow(1.0);
        assert!(take(&mut all).unwrap().is_empty());
        let mut open = arrow(1.0);
        open.lines.remove(1);
        assert!(take(&mut open).unwrap().is_empty());
    }

    /// As a program writes a filled head: strokes from the tip, no line across, and the line of the note from a corner.
    #[test]
    fn a_fan_of_strokes_with_its_line_at_a_corner_is_a_head() {
        let (tip, p, q, r) = ([100.0, 50.0], [107.0, 49.2], [107.0, 50.7], [104.2, 50.2]);
        let lines = vec![
            (p, tip),
            (tip, q),
            (q, tip),
            (q, r),
            (r, tip),
            (p, [140.0, 46.0]),
        ];
        let mut all = Group {
            lines,
            ..Group::default()
        };
        assert_eq!(take(&mut all).unwrap().len(), 6);
    }

    #[test]
    fn the_point_of_a_drill_is_no_head() {
        let (tip, p, q) = ([100.0, 50.0], [103.0, 45.0], [103.0, 55.0]);
        let lines = vec![(tip, p), (p, q), (q, tip), ([103.0, 50.0], [160.0, 50.0])];
        let mut all = Group {
            lines,
            ..Group::default()
        };
        assert!(take(&mut all).unwrap().is_empty());
    }
}
