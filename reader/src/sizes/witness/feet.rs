//! What the ends of a place stand for: along its extension lines, with their gaps, to the edge, the corner or the middle from which
//! they come. And the views: the heaps of lines that are neither marks nor extension lines.
//! Provenance: original code; that an extension line begins a small gap from the part is common practice on drawings.

use super::super::arrows::Arrows;
use super::super::geometry::{
    Area, along, around, box_of, cross, dot, grown, holds, minus, to_segment, unit,
};
use super::super::ground::{Ground, Shape};
use super::{Span, Way};
use crate::shapes::{Point, distance};
use std::collections::HashSet;

/// Points: the largest gap between an extension line and the part, and between two lines of one view.
const GAP: f64 = 9.0;
const HEAP: f64 = 3.0;
/// Of the page: what is longer belongs to the sheet.
const RIM: f64 = 0.85;

/// The line across the dimension line at this tip, from the tip to its end on each side.
fn across(ground: &Ground, tip: Point, way: Point) -> Vec<(usize, [Point; 2])> {
    let here = ground.lines_in(around(tip, 0.6)).into_iter();
    here.filter(|(_, [a, b])| {
        distance(*a, *b) > 2.0
            && cross(way, unit(minus(*b, *a))).abs() > 0.3
            && to_segment(tip, *a, *b) < 0.6
    })
    .collect()
}

/// Where the ray from `at` meets something within the gap, not counting the lines in `not`.
fn meets(ground: &Ground, at: Point, way: Point, not: &HashSet<usize>) -> Option<Point> {
    let end = along(at, way, GAP);
    let mut best: Option<f64> = None;
    for shape in ground.near.within(grown(box_of(&[at, end]), 0.5)) {
        let s = match shape {
            Shape::Line(i) if not.contains(&i) => None,
            Shape::Line(i) => {
                let [a, b] = ground.lines[i].ends;
                let (d, u) = (minus(a, at), minus(b, a));
                let turn = cross(way, u);
                if turn.abs() < 0.05 * distance(a, b) {
                    // It goes on along the edge itself.
                    [a, b]
                        .iter()
                        .map(|p| minus(*p, at))
                        .filter(|d| cross(way, *d).abs() < 0.5)
                        .map(|d| dot(way, d))
                        .filter(|s| (-0.5..=GAP).contains(s))
                        .min_by(f64::total_cmp)
                } else {
                    let (s, t) = (cross(d, u) / turn, cross(d, way) / turn);
                    let slip = 0.6 / distance(a, b).max(0.6);
                    (s > -0.5 && s <= GAP && t > -slip && t < 1.0 + slip).then_some(s)
                }
            }
            Shape::Arc(i) => {
                let c = &ground.arcs[i];
                let d = minus(at, c.centre);
                let (half, rest) = (dot(d, way), dot(d, d) - c.radius * c.radius);
                let root = half * half - rest;
                // An extension line can touch a round from the side.
                let root = if root.abs() < 0.8 * c.radius {
                    root.max(0.0)
                } else {
                    root
                };
                (root >= 0.0)
                    .then(|| -half - root.sqrt())
                    .filter(|s| *s > -0.5 && *s <= GAP)
            }
        };
        if let Some(s) = s {
            best = Some(best.map_or(s, |b: f64| b.min(s)));
        }
    }
    best.map(|s| along(at, way, s.max(0.0)))
}

/// The middle of a round on this line: then it is the middle line of the round, and the size goes to there.
fn middle_on(ground: &Ground, tip: Point, end: Point) -> Option<Point> {
    let on = ground.arcs.iter().filter(|a| {
        a.sweep > 3.0
            && a.radius > 1.0
            && distance(a.centre, tip) > 6.0
            && to_segment(a.centre, tip, end) < 0.4
            && distance(a.centre, end) > 0.5 * a.radius
    });
    on.map(|a| a.centre)
        .min_by(|a, b| distance(*a, tip).total_cmp(&distance(*b, tip)))
}

/// The foot of a tip, and the lines that lead there. Without an extension line it is the tip itself.
fn foot(ground: &Ground, tip: Point, way: Point) -> (Point, Vec<usize>) {
    let lines = across(ground, tip, way);
    let not: HashSet<usize> = lines.iter().map(|l| l.0).collect();
    let mut best: Option<(f64, Point)> = None;
    for (_, [a, b]) in &lines {
        for end in [*a, *b] {
            let out = distance(end, tip);
            // The short end goes a little over the dimension line.
            if out < 6.0 {
                continue;
            }
            let u = unit(minus(end, tip));
            let foot = middle_on(ground, tip, end).or_else(|| meets(ground, end, u, &not));
            if let Some(p) = foot
                && best.is_none_or(|b| out > b.0)
            {
                best = Some((out, p));
            }
        }
    }
    match best {
        Some((_, p)) => (p, lines.into_iter().map(|l| l.0).collect()),
        // A tip at the edge itself.
        None => (tip, Vec::new()),
    }
}

fn joined(a: Area, b: Area) -> bool {
    a[0] - HEAP < b[2] && b[0] - HEAP < a[2] && a[1] - HEAP < b[3] && b[1] - HEAP < a[3]
}

/// The boxes of the lines and rounds that touch each other, but for those in `not`.
fn heaps(ground: &Ground, not: &HashSet<usize>) -> Vec<Area> {
    let lines = ground.lines.iter().enumerate();
    let is_rim = |a: &Area| a[2] - a[0] > RIM * ground.width || a[3] - a[1] > RIM * ground.height;
    let lines = lines
        .filter(|(i, _)| !not.contains(i))
        .map(|(_, l)| box_of(&l.ends));
    let arcs = ground.arcs.iter().map(|a| box_of(&a.points(12)));
    let pictures = ground.opaque.iter().copied();
    let mut out: Vec<Area> = Vec::new();
    for mut one in lines.chain(arcs).chain(pictures).filter(|a| !is_rim(a)) {
        loop {
            let before = out.len();
            out.retain(|o| {
                let touches = joined(*o, one);
                if touches {
                    one = [
                        one[0].min(o[0]),
                        one[1].min(o[1]),
                        one[2].max(o[2]),
                        one[3].max(o[3]),
                    ];
                }
                !touches
            });
            if out.len() == before {
                break;
            }
        }
        out.push(one);
        if out.len() > 2000 {
            break;
        }
    }
    out
}

/// Gives each place its feet and its view, and gives the views that have a place.
pub fn stand(ground: &Ground, arrows: &Arrows, spans: &mut [Span]) -> Vec<Area> {
    let mut marks: HashSet<usize> = HashSet::new();
    for s in spans.iter_mut().filter(|s| s.way != Way::Angle) {
        if s.way == Way::Leader {
            continue;
        }
        let way = unit(minus(s.to, s.from));
        let (p, q) = (foot(ground, s.from, way), foot(ground, s.to, way));
        s.feet = [p.0, q.0];
        if !s.through {
            marks.extend(p.1.into_iter().chain(q.1));
            let ends = [
                along(s.from, way, -s.tails[0]),
                along(s.to, way, s.tails[1]),
            ];
            for (l, [a, b]) in ground.lines_in(grown(box_of(&ends), 0.6)) {
                if [a, b]
                    .iter()
                    .all(|e| to_segment(*e, ends[0], ends[1]) < 0.6)
                {
                    marks.insert(l);
                }
            }
        }
    }
    for s in spans.iter() {
        for w in s
            .arms
            .iter()
            .filter(|_| s.way != Way::Angle)
            .flat_map(|p| p.windows(2))
        {
            for (l, ends) in ground.lines_in(grown(box_of(w), 0.6)) {
                if ends.iter().all(|e| to_segment(*e, w[0], w[1]) < 0.6) {
                    marks.insert(l);
                }
            }
        }
    }
    for a in &arrows.all {
        let area = around(a.tip, 1.2 * a.long);
        let own = ground.lines_in(area).into_iter();
        marks.extend(
            own.filter(|(_, l)| l.iter().all(|e| holds(area, *e, 0.0)))
                .map(|l| l.0),
        );
    }
    let heaps = heaps(ground, &marks);
    let away = |b: &Area, p: Point| {
        let gap = |i: usize| (b[i] - p[i]).max(p[i] - b[i + 2]).max(0.0);
        gap(0).hypot(gap(1))
    };
    let mut used: Vec<Area> = Vec::new();
    for s in spans.iter_mut() {
        let far = |b: &Area| away(b, s.feet[0]) + away(b, s.feet[1]);
        let near = heaps
            .iter()
            .map(|b| (far(b), b))
            .filter(|x| x.0 < 4.0 * GAP);
        let size = |b: &Area| (b[2] - b[0]) * (b[3] - b[1]);
        // Of heaps that are as near, the larger one: small ones are signs.
        let best = near.min_by(|a, b| {
            let key = |x: &(f64, &Area)| (x.0 / 3.0).floor();
            key(a)
                .total_cmp(&key(b))
                .then(size(b.1).total_cmp(&size(a.1)))
        });
        let Some((_, view)) = best else { continue };
        let known = used.iter().position(|u| u == view);
        s.view = Some(known.unwrap_or(used.len()));
        if known.is_none() {
            used.push(*view);
        }
    }
    used
}
