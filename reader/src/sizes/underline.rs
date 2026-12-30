//! A number with a line under it: so a sheet calls one size not to scale (#301).
//! Provenance: original code; plane geometry. What is made of it: docs/decisions/301-sanity.md.

use super::ground::Ground;
use super::run::Run;
use crate::shapes::Point;

/// Heights of the letters: how far below the letters' own line it is drawn.
const BELOW: [f64; 2] = [0.02, 0.45];
/// The same: how far its ends are from those of the number. A dimension line, a shoulder or a table goes on.
const ENDS: f64 = 0.35;
/// Points: what is so near to an end of it belongs to it: an arrow, an extension line, a leader or the side of a box.
const TOUCH: f64 = 0.6;

/// Whether anything but the line itself ends at this place or runs through it.
fn is_touched(ground: &Ground, line: usize, at: Point) -> bool {
    let area = super::geometry::around(at, TOUCH);
    let is_other = |(i, [a, b]): &(usize, [Point; 2])| {
        *i != line && super::geometry::to_segment(at, *a, *b) < TOUCH
    };
    ground.lines_in(area).iter().any(is_other)
        || !ground.heads.within(area).is_empty()
        || !ground.arcs_in(area).is_empty()
}

/// Where the number ends, as far as the letters are about equally wide: words can stand behind it.
fn number_ends(r: &Run) -> f64 {
    let all = r.text.chars().count().max(1);
    let first = r.text.split_whitespace().next().unwrap_or_default();
    r.x0 + (r.x1 - r.x0) * first.chars().count() as f64 / all as f64
}

/// Whether the number is underlined, by one line of its own.
pub fn is_underlined(r: &Run, ground: &Ground) -> bool {
    let e = r.size;
    let ends = [r.x1, number_ends(r)];
    let area = r.area(r.x0, r.x1, r.y - BELOW[1] * e, r.y - BELOW[0] * e);
    let is_its = |(i, [a, b]): &(usize, [Point; 2])| {
        let below = [a, b].map(|p| (r.y - p[1]) / e);
        let (from, to) = (a[0].min(b[0]), a[0].max(b[0]));
        (a[1] - b[1]).abs() < 0.05 * e
            && below.iter().all(|v| (BELOW[0]..=BELOW[1]).contains(v))
            && (from - r.x0).abs() < ENDS * e
            && ends.iter().any(|x| (to - x).abs() < ENDS * e)
            && !ground.lines[*i].dash
            && !ground.lines[*i]
                .ends
                .iter()
                .any(|p| is_touched(ground, *i, *p))
    };
    r.lines(ground, area).iter().any(is_its)
}
