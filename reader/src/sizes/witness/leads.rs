//! Lines that lead from a place to a number away from it: a leader with its shoulder, and the bent thin line of a number that was
//! pulled away from its dimension line.
//! Provenance: original code; the leaders are followed by the reader's own `leaders_of` (leaders.rs).

use super::super::arrows::{Arrow, Arrows, far_end};
use super::super::geometry::{
    along, around, back, box_of, cross, dot, grown, minus, to_segment, unit,
};
use super::super::ground::Ground;
use super::super::leaders::{Circle, circle_at, leaders_of};
use super::{Span, Way};
use crate::shapes::{Point, distance};
use std::collections::HashSet;

/// Points: ends that meet.
const MEET: f64 = 0.6;
/// How many pieces a bent line may have.
const PIECES: usize = 4;

/// From the end of a line on, while exactly one other line goes on from there. `gone`: lines that are not taken.
fn onward(
    ground: &Ground,
    arrows: &Arrows,
    start: [Point; 2],
    gone: &mut HashSet<usize>,
) -> Vec<Point> {
    let mut path = start.to_vec();
    for _ in 0..PIECES {
        let (last, before) = (path[path.len() - 1], path[path.len() - 2]);
        let way = unit(minus(last, before));
        let here = arrows.ends.within(around(last, MEET)).into_iter();
        let next: Vec<(usize, Point)> = here
            .filter(|l| !gone.contains(l))
            .map(|l| (l, far_end(ground.lines[l].ends, last)))
            .filter(|(_, p)| distance(*p, last) > 1.0 && dot(way, unit(minus(*p, last))) > -0.95)
            .collect();
        // The same line drawn twice is one.
        let Some((line, p)) = next.first().copied() else {
            break;
        };
        if next.iter().any(|(_, q)| distance(*q, p) > MEET) {
            break;
        }
        gone.insert(line);
        gone.extend(next.iter().map(|n| n.0));
        path.push(p);
    }
    path
}

/// The bent lines that begin at the ends of the dimension line, or at a point of it.
pub fn arms(ground: &Ground, arrows: &Arrows, span: &Span) -> Vec<Vec<Point>> {
    let way = unit(minus(span.to, span.from));
    let (p, q) = (
        along(span.from, way, -span.tails[0]),
        along(span.to, way, span.tails[1]),
    );
    let long = distance(p, q);
    let mut out = Vec::new();
    for (l, ends) in ground.lines_in(grown(box_of(&[p, q]), MEET)) {
        for (at, far) in [(ends[0], ends[1]), (ends[1], ends[0])] {
            let slant = cross(way, unit(minus(far, at))).abs();
            // A line that crosses at a tip is an extension line, or the side of an arrow.
            // Arrows from outside have no sides between the two tips.
            let is_between = dot(minus(at, span.from), minus(at, span.to)) < 0.0;
            let head = if span.way == Way::Outside && is_between {
                0.0
            } else {
                1.2 * leg(arrows, span)
            };
            let near_tip = [span.from, span.to]
                .iter()
                .any(|t| distance(*t, at) < head.max(3.0));
            if to_segment(at, p, q) > MEET
                || slant < 0.05
                || distance(at, far) < 3.0
                || distance(far, at) > 0.8 * ground.width
                || near_tip && (distance(at, p) > MEET && distance(at, q) > MEET || long < 1.0)
            {
                continue;
            }
            // Only what ends on this line, not what crosses it, and not at right angles in the middle, as the lines of the part do.
            let at_end = distance(at, p) < MEET || distance(at, q) < MEET;
            if !at_end && slant > 0.99 {
                continue;
            }
            let mut gone = HashSet::from([l]);
            let path = onward(ground, arrows, [at, far], &mut gone);
            let end = path[path.len() - 1];
            let is_tip = !arrows.tips.within(around(end, 1.0)).is_empty();
            if !is_tip {
                out.push(path);
            }
        }
    }
    out.truncate(6);
    out
}

fn leg(arrows: &Arrows, span: &Span) -> f64 {
    let all = span.marks.iter().map(|m| arrows.all[*m].long);
    all.fold(0.0, f64::max)
}

/// The line behind an arrow to its free end, straight or bent, also when it meets others there.
fn paths(ground: &Ground, arrows: &Arrows, a: &Arrow) -> Vec<Vec<Point>> {
    let mut out = leaders_of(ground, &arrows.ends, a);
    // The reader stops where two lines go on from one end. A shoulder drawn twice is one line.
    for path in &mut out {
        if let [.., before, last] = path[..] {
            let on = onward(
                ground,
                arrows,
                [before, last],
                &mut own(ground, arrows, path),
            );
            path.extend(on.into_iter().skip(2));
        }
    }
    out
}

/// The lines that make up this path.
fn own(ground: &Ground, arrows: &Arrows, path: &[Point]) -> HashSet<usize> {
    let pieces = path.windows(2).flat_map(|w| {
        let here = arrows.ends.within(around(w[1], MEET)).into_iter();
        let is_it = |l: &usize| {
            let far = far_end(ground.lines[*l].ends, w[1]);
            dot(unit(minus(far, w[1])), unit(minus(w[0], w[1]))) > 0.999
        };
        here.filter(is_it).collect::<Vec<_>>()
    });
    pieces.collect()
}

/// Each arrow whose line leads away to a free end. `pairs`: the dimension lines; the arrows of a clear one are no leaders.
pub fn leaders(ground: &Ground, arrows: &Arrows, circles: &[Circle], pairs: &[Span]) -> Vec<Span> {
    let is_clear = |s: &&Span| matches!(s.way, Way::Inside | Way::Slash) && !s.through;
    let taken = pairs
        .iter()
        .filter(is_clear)
        .flat_map(|s| s.marks.iter().copied());
    let taken: HashSet<usize> = taken.collect();
    let mut out = Vec::new();
    for (i, a) in arrows.all.iter().enumerate() {
        let is_level = a.way[0].abs() > 0.999 || a.way[1].abs() > 0.999;
        let circle = circle_at(ground, a, circles).map(|c| &circles[c]);
        // The arrow of a dimension line stands level or upright; a leader seldom does, but when it shows a round.
        if taken.contains(&i) || a.slash || (is_level && circle.is_none()) {
            continue;
        }
        let arms: Vec<Vec<Point>> = paths(ground, arrows, a)
            .into_iter()
            .filter(|p| circle.is_some() || dot(minus(p[1], p[0]), back(a.way)) > 0.0)
            .collect();
        if arms.is_empty() {
            continue;
        }
        let same = |c: &&Circle| {
            circle.is_some_and(|o| {
                distance(c.centre, o.centre) < 0.5 && (c.radius - o.radius).abs() > 0.3
            })
        };
        out.push(Span {
            view: None,
            from: a.tip,
            to: a.tip,
            feet: [a.tip, a.tip],
            way: Way::Leader,
            round: circle.map(|c| (c.centre, c.radius)),
            others: circles.iter().filter(same).map(|c| c.radius).collect(),
            angle: None,
            tails: [0.0; 2],
            arms,
            marks: vec![i],
            through: false,
            bare: false,
        });
    }
    out
}
