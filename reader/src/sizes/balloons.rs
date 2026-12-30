//! Circles with numbers in them (balloons) and their leader lines: they are no rules of a table (#64).
//! Provenance: original code, after `own.rs` and `boxes.rs` of this repository.

use super::boxes::ring_of;
use super::geometry::{around, to_segment};
use super::ground::Ground;
use super::run::Run;
use crate::shapes::{Point, distance};
use std::collections::HashSet;

pub struct Balloons {
    /// Runs that are short numbers alone in a small circle.
    pub runs: HashSet<usize>,
    /// Lines in `ground.lines` that make up such circles or lead from them.
    pub lines: HashSet<usize>,
}

pub fn is_number(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 3
        && text.bytes().all(|c| c.is_ascii_digit())
        && text.parse::<u32>().is_ok_and(|n| n >= 1)
}

pub fn circle_of(ground: &Ground, r: &Run) -> Option<(Point, f64, Vec<usize>)> {
    let (at, em) = (r.middle(), r.size);
    let arc = ground
        .arcs_in(around(at, 1.0))
        .into_iter()
        .map(|(_, a)| a)
        .filter(|a| {
            a.sweep > 6.0
                && a.radius > 0.6 * em
                && a.radius < 2.0 * em
                && distance(a.centre, at) < 0.4 * em
        })
        .min_by(|a, b| a.radius.total_cmp(&b.radius));
    if let Some(a) = arc {
        return Some((a.centre, a.radius, Vec::new()));
    }
    let near = ground.lines_in(around(at, 2.5 * em));
    let strokes: Vec<[Point; 2]> = near.iter().map(|(_, ends)| *ends).collect();
    let ring = ring_of(&strokes, 3.0 * em)?;
    if ring.radius > 0.6 * em && ring.radius < 2.0 * em && distance(ring.centre, at) < 0.4 * em {
        let lines = ring.own.into_iter().map(|i| near[i].0).collect();
        return Some((ring.centre, ring.radius, lines));
    }
    None
}

/// Is `[p, q]` a short radial shelf from the circle `(c, r)` in the text's axes?
fn is_shelf(run: &Run, c: Point, r: f64, p: Point, q: Point) -> bool {
    let ([u0, v0], [u1, v1], [uc, vc]) = (run.local(p), run.local(q), run.local(c));
    let flat = (v0 - v1).abs() < 0.5 && (v0 - vc).abs() < 0.45 * r;
    let upright = (u0 - u1).abs() < 0.5 && (u0 - uc).abs() < 0.45 * r;
    let outward = distance(p, c) < 0.25 * r
        || (q[0] - p[0]) * (p[0] - c[0]) + (q[1] - p[1]) * (p[1] - c[1]) > 0.0;
    (flat || upright) && outward && distance(p, q) <= 6.0 * r
}

/// If `q` is a clean degree-2 bend with no arrow head and no line passing through it, return the next line's index.
pub fn next_leg(ground: &Ground, idx: usize, q: Point) -> Option<usize> {
    if !ground.heads.within(around(q, 1.5)).is_empty() {
        return None;
    }
    let mut joined = Vec::new();
    for (k, [u, v]) in ground.lines_in(around(q, 0.8)) {
        if k == idx {
            continue;
        }
        let (du, dv) = (distance(q, u), distance(q, v));
        if du < 0.6 || dv < 0.6 {
            joined.push(k);
        } else if to_segment(q, u, v) < 0.6 {
            return None;
        }
    }
    (joined.len() == 1).then(|| joined[0])
}

pub fn balloons_of(ground: &Ground, runs: &[Run]) -> Balloons {
    let mut found = Vec::new();
    let mut run_set = HashSet::new();
    let mut lines = HashSet::new();
    for (i, r) in runs.iter().enumerate() {
        if r.frame.is_none()
            && is_number(&r.text)
            && let Some((centre, radius, own)) = circle_of(ground, r)
        {
            run_set.insert(i);
            lines.extend(own);
            found.push((i, centre, radius));
        }
    }
    for (i, c, r) in found {
        let on_circle = |p: Point| (distance(p, c) - r).abs() <= 0.25 * r + 0.8;
        let in_or_on = |p: Point| on_circle(p) || distance(p, c) < 0.25 * r;
        let inside = |p: Point| distance(p, c) <= r + 0.25 * r + 0.8;
        for (idx, [e0, e1]) in ground.lines_in(around(c, r + 1.5)) {
            if inside(e0) && inside(e1) {
                lines.insert(idx);
                continue;
            }
            for (p, q) in [(e0, e1), (e1, e0)] {
                if in_or_on(p) && distance(q, c) > r + 0.8 {
                    lines.insert(idx);
                    if is_shelf(&runs[i], c, r, p, q)
                        && let Some(leg) = next_leg(ground, idx, q)
                    {
                        lines.insert(leg);
                    }
                    break;
                }
            }
        }
    }
    Balloons {
        runs: run_set,
        lines,
    }
}
