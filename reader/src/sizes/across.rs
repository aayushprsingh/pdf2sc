//! A plain number across a whole circle (#301): the dimension line stands outside of the circle, and lines lead from its two ends to
//! the two sides of the circle. Then it is the diameter, also when nobody wrote a Ø before it.
//! Provenance: original code; the case is `std-circle-bare-number` of `tests/charts/cases`.

use super::assign::Got;
use super::finish::WHOLE;
use super::geometry::{back, cross, dot, middle, minus};
use super::ground::Ground;
use super::join::{Drawn, Item};
use super::leaders::Circle;
use super::pairs::{Pair, drawn};
use super::reading::Sort;

/// Points: so far are the ends of the line from the sides of the circle at most, measured along the line.
const OFF: f64 = 0.4;
/// Points: so far from the dimension line can the line to the circle begin, and so far before the circle can it end.
const BEGIN: f64 = 1.5;
const GAP: f64 = 12.0;

/// Do lines lead from both ends of this dimension line to the sides of the circle, and end there? The edge of a square around the
/// circle begins before its side and runs on behind it.
fn leads_to(ground: &Ground, d: &Pair, c: &Circle) -> bool {
    let to = minus(c.centre, middle(d.p, d.q));
    let away = cross(d.way, to);
    if (c.radius - d.long / 2.0).abs() > OFF || dot(d.way, to).abs() > OFF || away.abs() <= c.radius
    {
        return false;
    }
    let side = [-d.way[1], d.way[0]];
    let up = if away > 0.0 { side } else { back(side) };
    let far = away.abs();
    let near = GAP.min(0.5 * c.radius);
    [d.p, d.q].into_iter().all(|end| {
        let mut parts = drawn(ground, end, up, -BEGIN, far + c.radius).into_iter();
        parts.any(|[from, to]| from < BEGIN && to > far - near && to < far + near)
    })
}

/// Gives each plain number at such a line the circle that it is across. What a person sees then is a diameter that asks for its sign.
pub fn across_circles(items: &[Item], got: &mut [Option<Got>], drawn: &Drawn, ground: &Ground) {
    for (item, got) in items.iter().zip(got) {
        let main = &item.main;
        let plain = main.sort == Sort::Length && main.words.is_empty() && main.either.is_none();
        let Some(place) = got.as_mut().map(|g| &mut g.place).filter(|_| plain) else {
            continue;
        };
        let (Some(pair), None, None) = (place.pair, place.circle, place.turn) else {
            continue;
        };
        let mut all = drawn.circles.iter();
        let is_its = |c: &Circle| c.sweep > WHOLE && leads_to(ground, &drawn.pairs[pair], c);
        place.circle = all.position(is_its);
    }
}
