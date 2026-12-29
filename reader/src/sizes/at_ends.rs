//! Are the numbers of a sheet text, though none was joined to what it measures? A logo or a word that is drawn as shapes does not say
//! that the numbers are drawn too (#188). A number that is a size has a line that ends at it: the dimension line on both sides of its
//! gap, or the leader.
//! Provenance: original code; plane geometry.

use super::geometry::{Area, cross, grown, holds, middle, minus, unit};
use super::ground::Ground;
use crate::shapes::{Point, distance};
use crate::{Page, Text};

/// So many numbers with a line that ends at them: fewer can be chance, or the few texts of a sheet whose numbers are drawn.
const ENOUGH: usize = 3;
/// Of the height of its letters: how far from the text its line ends, how far beside its middle the line runs, and how long it is.
const GAP: f64 = 0.5;
const BESIDE: f64 = 0.15;
const LONG: f64 = 0.5;

/// The box of a text that stands level: from its foot to the head of its digits.
fn level(t: &Text) -> Option<Area> {
    let [x, y] = t.at;
    (t.along[0] > 0.999).then_some([x, y - 0.7 * t.height, x + t.width, y])
}

/// Does a line end beside this box and point at its middle?
fn has_line(ground: &Ground, area: Area, high: f64) -> bool {
    let at = middle([area[0], area[1]], [area[2], area[3]]);
    let near = grown(area, GAP * high);
    let points_at = |end: Point, other: Point| {
        let way = unit(minus(end, other));
        let is_next = holds(near, end, 0.0) && !holds(near, other, 0.0);
        is_next && cross(way, minus(at, end)).abs() < BESIDE * high
    };
    ground.lines_in(near).into_iter().any(|(_, [a, b])| {
        distance(a, b) > LONG * high
            && !crosses(area, [a, b])
            && (points_at(a, b) || points_at(b, a))
    })
}

/// A line that runs through the text, or under it, does not end at it.
fn crosses(area: Area, ends: [Point; 2]) -> bool {
    (0..2).any(|k| {
        let [low, high] = [ends[0][k].min(ends[1][k]), ends[0][k].max(ends[1][k])];
        low < area[k] - 0.1 && high > area[k + 2] + 0.1
    })
}

/// The numbers that are text and have a line that ends at them, when there are enough of them.
pub fn numbers_at_lines(page: &Page) -> Option<Vec<&str>> {
    let ground = Ground::new(page);
    let is_one = |t: &&Text| {
        t.text.contains(|c: char| c.is_ascii_digit())
            && level(t).is_some_and(|area| has_line(&ground, area, t.height))
    };
    let all: Vec<&str> = page
        .texts
        .iter()
        .filter(is_one)
        .map(|t| t.text.as_str())
        .collect();
    (all.len() >= ENOUGH).then_some(all)
}
