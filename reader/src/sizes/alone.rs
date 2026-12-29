//! Numbers that are on a page and measure nothing: the number of the page, a year in a caption (#50).
//! Provenance: after `besideLine` in `web/page/read-drawn.js`, of this repository.

use super::geometry::{Area, around, box_of, cross, grown, minus};
use super::ground::{Ground, Shape};
use super::{Kind, Size, Sizes};
use crate::Page;
use crate::shapes::distance;

/// Points: so near to its end is what a line ends at.
const END: f64 = 0.5;

/// Does a line run close to this size, with something drawn at one of its ends? Its arrows can have a form that nobody knows here.
/// At the rule over the number of a page there is nothing.
fn beside_line(size: &Size, ground: &Ground) -> bool {
    let high = distance(size.corners[0], size.corners[3]);
    let area: Area = grown(box_of(&size.corners), high);
    let way = |i: usize| {
        let [a, b] = ground.lines[i].ends;
        (minus(b, a), distance(a, b))
    };
    let across = |i: usize, k: usize| {
        let [(a, long), (b, other)] = [way(i), way(k)];
        cross(a, b).abs() > 0.1 * long * other
    };
    ground.near.within(area).into_iter().any(|shape| {
        let Shape::Line(i) = shape else {
            return false;
        };
        ground.lines[i].ends.iter().any(|end| {
            let at = around(*end, END);
            let meets = |s: Shape| matches!(s, Shape::Line(k) if across(i, k));
            !ground.shapes.within(at).is_empty() || ground.near.within(at).into_iter().any(meets)
        })
    })
}

/// Do all of these stand away from each line of the drawing, on a sheet without a dimension line? A diameter can count without its
/// line, so it is never alone.
pub fn are_alone(page: &Page, sizes: &Sizes, read: &[&Size]) -> bool {
    let is_plain = |s: &&Size| s.points.is_empty() && matches!(s.kind, Kind::Length | Kind::Angle);
    if !sizes.bare.is_empty() || !read.iter().all(is_plain) {
        return false;
    }
    let ground = Ground::new(page);
    !read.iter().any(|s| beside_line(s, &ground))
}
