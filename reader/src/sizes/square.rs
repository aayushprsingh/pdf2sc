//! Square brackets around a number that are drawn as strokes (#301): many programs draw them around the second unit of a size.
//! They are known by their form alone, and only both together, with nothing between them and the number. What stands in them asks
//! in guard.rs, unless it is the second unit of a size that was read.
//! Provenance: original code; plane geometry.

use super::geometry::{Area, box_of, cross, minus};
use super::ground::{Ground, Shape};
use super::run::Run;
use super::sign::{Sign, sign_but};
use crate::shapes::Point;
use std::collections::HashSet;

/// All in heights of the letters. How high a bracket is, and how far from its number.
const HIGH: [f64; 2] = [0.9, 1.8];
const AWAY: f64 = 1.5;
/// So much can two ends that meet be apart, and a level stroke be off.
const SLIP: f64 = 0.05;
/// The width of a letter is only roughly known.
const LETTER: f64 = 0.12;
/// How long its level strokes are, in heights of the bracket.
const FEET: [f64; 2] = [0.08, 0.45];
/// More strokes at one number are no brackets.
const MOST: usize = 200;
/// An arc is looked at in so many steps.
const ARC: usize = 64;

/// Both brackets of a number.
pub struct Square {
    pub own: Vec<Shape>,
    /// Where they begin and end along the letters.
    pub edges: [f64; 2],
}

struct Side {
    own: Vec<Shape>,
    /// Its upright stroke, and its foot and head.
    x: f64,
    low: f64,
    high: f64,
}

/// A straight stroke in the axes of the run, from left to right, or from its foot to its head.
struct Stroke {
    shape: Shape,
    ends: [Point; 2],
}

fn strokes_in(ground: &Ground, r: &Run, zone: Area) -> Vec<Stroke> {
    let all = r.lines(ground, zone).into_iter();
    all.map(|(i, [a, b])| {
        let is_level = (a[1] - b[1]).abs() < (a[0] - b[0]).abs();
        let is_back = if is_level { a[0] > b[0] } else { a[1] > b[1] };
        Stroke {
            shape: Shape::Line(i),
            ends: if is_back { [b, a] } else { [a, b] },
        }
    })
    .collect()
}

/// The bracket of this upright stroke: `way` is 1 for "[" and -1 for "]". A stroke that a program wrote twice counts once.
fn side(strokes: &[Stroke], spine: &Stroke, way: f64, em: f64) -> Option<Side> {
    let slip = SLIP * em;
    let [foot, head] = spine.ends;
    let high = head[1] - foot[1];
    if (foot[0] - head[0]).abs() > slip || !(HIGH[0] * em..=HIGH[1] * em).contains(&high) {
        return None;
    }
    let is_at = |p: Point, q: Point| (p[0] - q[0]).abs() < slip && (p[1] - q[1]).abs() < slip;
    let is_foot = |s: &&Stroke, at: Point| {
        let [a, b] = s.ends;
        let (near, far) = if way > 0.0 { (a, b) } else { (b, a) };
        let long = (far[0] - near[0]) * way;
        is_at(near, at) && (a[1] - b[1]).abs() < slip && {
            let [least, most] = FEET.map(|f| f * high);
            (least..=most).contains(&long)
        }
    };
    let feet = [foot, head].map(|at| {
        strokes
            .iter()
            .filter(|s| is_foot(s, at))
            .collect::<Vec<_>>()
    });
    if feet.iter().any(Vec::is_empty) {
        return None;
    }
    let twins = strokes
        .iter()
        .filter(|s| is_at(s.ends[0], foot) && is_at(s.ends[1], head));
    Some(Side {
        own: (twins.chain(feet.into_iter().flatten()))
            .map(|s| s.shape)
            .collect(),
        x: foot[0],
        low: foot[1],
        high: head[1],
    })
}

/// Does this line or arc go through the box? Its own box can be much larger than what is drawn.
fn is_in(ground: &Ground, shape: Shape, [x0, y0, x1, y1]: Area) -> bool {
    let corners = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    let crosses = |a: Point, b: Point| {
        let side = corners.map(|p| cross(minus(b, a), minus(p, a)));
        let own = box_of(&[a, b]);
        side.iter().any(|d| *d <= 0.0)
            && side.iter().any(|d| *d >= 0.0)
            && own[0] <= x1
            && own[2] >= x0
            && own[1] <= y1
            && own[3] >= y0
    };
    match shape {
        Shape::Line(i) => crosses(ground.lines[i].ends[0], ground.lines[i].ends[1]),
        Shape::Arc(i) => {
            ground.work.add(ARC);
            let points = ground.arcs[i].points(ARC);
            points.windows(2).any(|w| crosses(w[0], w[1]))
        }
    }
}

/// Is anything drawn between the bracket and its number, or at the back of the upright stroke? Then it is no plain bracket.
fn is_free(ground: &Ground, r: &Run, one: &Side, way: f64) -> bool {
    let slip = SLIP * r.size;
    let to = if way > 0.0 { r.x0 } else { r.x1 };
    let (from, to) = (one.x - way * slip, to - way * LETTER * r.size);
    let room = r.area(
        from.min(to),
        from.max(to),
        one.low + 2.0 * slip,
        one.high - 2.0 * slip,
    );
    let is_other = |s: &Shape| !one.own.contains(s) && is_in(ground, *s, room);
    !ground.near.within(room).iter().any(is_other)
        && ground.shapes.within(room).is_empty()
        && ground.blots.within(room).is_empty()
}

/// The two square brackets around this number.
pub fn around(ground: &Ground, r: &Run) -> Option<Square> {
    let em = r.size;
    let zone = r.area(
        r.x0 - AWAY * em,
        r.x1 + AWAY * em,
        r.low - 0.6 * em,
        r.high + 0.6 * em,
    );
    let strokes = strokes_in(ground, r, zone);
    if strokes.len() > MOST {
        return None;
    }
    let level = |s: &Side| ((s.low + s.high) / 2.0 - (r.low + r.high) / 2.0).abs() < 0.35 * em;
    let find = |way: f64| {
        let edge = if way > 0.0 { r.x0 } else { r.x1 };
        let away = |s: &Side| (edge - s.x) * way;
        let all = strokes.iter().filter_map(|s| side(&strokes, s, way, em));
        let all = all.filter(|s| (0.0..=AWAY * em).contains(&away(s)) && level(s));
        let nearest = all.min_by(|a, b| away(a).total_cmp(&away(b)));
        nearest.filter(|s| is_free(ground, r, s, way))
    };
    let (left, right) = (find(1.0)?, find(-1.0)?);
    let is_pair = (left.low - right.low).abs() < 2.0 * SLIP * em
        && (left.high - right.high).abs() < 2.0 * SLIP * em;
    is_pair.then(|| Square {
        edges: [left.x, right.x],
        own: left.own.into_iter().chain(right.own).collect(),
    })
}

/// Does this number stand between two such brackets, with nothing else drawn before it? Then the other number of its size says
/// what the brackets are (second.rs); until then the number asks (guard.rs).
pub fn in_square(ground: &Ground, r: &Run) -> bool {
    around(ground, r).is_some_and(|s| {
        let own: HashSet<Shape> = s.own.iter().copied().collect();
        sign_but(ground, r, s.edges[0], r.x0 + 0.1 * r.size, &own) == Sign::None
    })
}
