//! Half of an arrow head (#188): a filled triangle on one side of its line only. One of its sides lies on the line, from the tip to
//! the foot, and from there its back goes out to the third corner, square or slanted away from the tip.
//! Provenance: original code; the form is common practice on drawings.

use super::arrows::{Arrow, line_of, round_of, touched};
use super::geometry::{cross, dot, minus, unit};
use super::ground::Ground;
use crate::shapes::{Point, distance};

/// Points: how long a head is from its tip to its foot.
const LONG: [f64; 2] = [1.0, 40.0];
/// Of that: how far behind the tip the third corner stands. Before the foot it would be a whole head, seen from one of its sides.
const BACK: [f64; 2] = [0.98, 1.8];
/// Of how far it stands behind: how far beside the line.
const BESIDE: [f64; 2] = [0.1, 0.6];

fn head([tip, foot, corner]: [Point; 3]) -> Option<Arrow> {
    let long = distance(tip, foot);
    let way = unit(minus(tip, foot));
    let out = minus(tip, corner);
    let (back, beside) = (dot(way, out), cross(way, out).abs());
    let is_in = |[low, high]: [f64; 2], n: f64| (low..=high).contains(&n);
    (is_in(LONG, long) && is_in(BACK, back / long) && is_in(BESIDE, beside / back)).then_some(
        Arrow {
            tip,
            way,
            long,
            slash: false,
        },
    )
}

/// Such a triangle can be a piece of any filled shape. So it counts only with the line or the round line that it lies on, and with
/// something to touch at its tip.
pub fn halves(ground: &Ground) -> Vec<Arrow> {
    let mut out = Vec::new();
    for f in &ground.fills {
        let [a, b, c] = f[..] else { continue };
        let ways = [
            [a, b, c],
            [a, c, b],
            [b, a, c],
            [b, c, a],
            [c, a, b],
            [c, b, a],
        ];
        out.extend(ways.into_iter().filter_map(head).filter_map(|head| {
            let line = line_of(ground, &head);
            let own = match line {
                Some(_) => None,
                None => Some(round_of(ground, &head)?),
            };
            touched(ground, &head, own).then_some(Arrow {
                way: line.unwrap_or(head.way),
                ..head
            })
        }));
    }
    out
}
