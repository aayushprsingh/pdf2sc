//! Arcs that touch lines and other arcs smoothly do so exactly, and end where they meet.
//! Provenance: original code. To satisfy one condition after the other until all hold is common practice.

use super::fit::{Circle, cross, dot, minus};
use super::lines::{Bow, Found, Stroke};
use super::tidy::{Slack, level, off, on_circle};
use crate::shapes::{Point, distance};
use std::f64::consts::TAU;

/// Times the slack of a tip, which is a quarter of a capital.
const FAR: f64 = 2.4;

/// The end of a line: its number, and whether it is the first one.
type End = (usize, bool);

enum Rule {
    /// The circle touches the line.
    Line(usize, usize),
    /// Two circles touch, from outside (1) or inside (-1).
    Rounds(usize, usize, f64),
}

/// What an end of an arc meets.
#[derive(Clone, Copy)]
enum Met {
    Line(End),
    Side(usize),
    Round(usize),
}

fn end_of(s: &Stroke, first: bool) -> Point {
    if first { s.a } else { s.b }
}

fn middle_off(c: &Circle, s: &Stroke) -> f64 {
    cross(s.way(), minus(c.centre, s.a))
}

/// What the arc meets at `p`: the end of a line first, then the side of a line or circle.
fn met(found: &Found, bow: usize, p: Point, slack: &Slack) -> Option<Met> {
    let mut best: Option<(f64, Met)> = None;
    let mut take = |gap: f64, what: Met| {
        if gap < 1.6 * slack.end && best.is_none_or(|b| gap < b.0) {
            best = Some((gap, what));
        }
    };
    let heavy = found.bows[bow].weight;
    for (i, s) in found.strokes.iter().enumerate() {
        // A thin line that ends at an outline is a leader or shows a size.
        let same = super::lines::alike(s.weight, heavy);
        for first in [true, false] {
            let more = if same { 0.0 } else { slack.end };
            take(distance(end_of(s, first), p) + more, Met::Line((i, first)));
        }
        take(
            off([s.a, s.b], p) + slack.end * if same { 0.5 } else { 1.2 },
            Met::Side(i),
        );
    }
    for (i, o) in found.bows.iter().enumerate().filter(|(i, _)| *i != bow) {
        let same = super::lines::alike(o.weight, heavy);
        let more = if same { 0.0 } else { slack.end };
        if !o.is_whole() {
            let gap = distance(o.at(0.0), p).min(distance(o.at(1.0), p));
            take(gap + more, Met::Round(i));
        } else {
            let gap = (distance(p, o.circle.centre) - o.circle.radius).abs();
            take(gap + 0.3 * slack.end + more, Met::Round(i));
        }
    }
    best.map(|b| b.1).or_else(|| touched(found, bow, p, slack))
}

/// A line that ends a little farther away, and that the circle touches: where a leader crosses that place, both stop too early.
fn touched(found: &Found, bow: usize, p: Point, slack: &Slack) -> Option<Met> {
    let Bow { circle, weight, .. } = &found.bows[bow];
    let far = FAR * slack.tip;
    let ends = found.strokes.iter().enumerate();
    let ends = ends.flat_map(|(i, s)| [(i, s, true), (i, s, false)]);
    let near = ends.filter_map(|(i, s, first)| {
        let end = end_of(s, first);
        let gap = distance(end, p);
        let touches = (middle_off(circle, s).abs() - circle.radius).abs() < slack.row;
        // The end lies before that place or a little behind it, and the line leads away from the arc.
        let foot = distance(touch(circle, s, p), end) < far;
        let is = gap < far && s.long() > far && touches && foot;
        (is && super::lines::alike(s.weight, *weight)).then_some((gap, Met::Line((i, first))))
    });
    near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|n| n.1)
}

fn rules_of(found: &Found, ends: &[[Option<Met>; 2]], slack: &Slack) -> Vec<Rule> {
    let near = 1.2 * slack.end;
    let mut out = Vec::new();
    for (k, mets) in ends.iter().enumerate() {
        let c = &found.bows[k].circle;
        for m in mets.iter().flatten() {
            match *m {
                Met::Line((i, _)) | Met::Side(i) => {
                    let gap = middle_off(c, &found.strokes[i]).abs() - c.radius;
                    if gap.abs() < near.min(0.2 * c.radius) {
                        out.push(Rule::Line(k, i));
                    }
                }
                Met::Round(i) => {
                    let o = &found.bows[i].circle;
                    let far = distance(c.centre, o.centre);
                    let from_outside = (far - c.radius - o.radius).abs();
                    let inside = (far - (c.radius - o.radius).abs()).abs();
                    if from_outside < near {
                        out.push(Rule::Rounds(k, i, 1.0));
                    } else if inside < near && far > 2.0 * near {
                        out.push(Rule::Rounds(k, i, -1.0));
                    }
                }
            }
        }
    }
    out
}

/// Moves the circles a little until each rule holds. A whole circle stays, and so does a line.
fn settle(found: &mut Found, rules: &[Rule]) {
    let stays: Vec<bool> = found.bows.iter().map(Bow::is_whole).collect();
    for _ in 0..200 {
        for rule in rules {
            match *rule {
                Rule::Line(k, i) => {
                    let s = &found.strokes[i];
                    let way = s.way();
                    let c = &mut found.bows[k].circle;
                    let d = middle_off(c, s);
                    let side = d.signum();
                    let wrong = (d.abs() - c.radius) / 2.0;
                    if stays[k] {
                        continue;
                    }
                    c.radius += wrong;
                    // `cross(way, x)` grows this way.
                    c.centre[0] += way[1] * side * wrong;
                    c.centre[1] -= way[0] * side * wrong;
                }
                Rule::Rounds(k, i, sign) => {
                    let (a, b) = (found.bows[k].circle, found.bows[i].circle);
                    let far = distance(a.centre, b.centre).max(1e-9);
                    let way = minus(a.centre, b.centre).map(|v| v / far);
                    let (goal, ra) = if sign > 0.0 {
                        (a.radius + b.radius, 1.0)
                    } else if a.radius > b.radius {
                        (a.radius - b.radius, 1.0)
                    } else {
                        (b.radius - a.radius, -1.0)
                    };
                    let rb = if sign > 0.0 { 1.0 } else { -ra };
                    let free = [k, i].map(|n| if stays[n] { 0.0 } else { 1.0 });
                    let all = 2.0 * (free[0] + free[1]);
                    if all == 0.0 {
                        continue;
                    }
                    let wrong = (far - goal) / all;
                    for (n, side, r) in [(k, -1.0, ra), (i, 1.0, rb)] {
                        if stays[n] {
                            continue;
                        }
                        let c = &mut found.bows[n].circle;
                        c.radius += r * wrong;
                        c.centre[0] += side * way[0] * wrong;
                        c.centre[1] += side * way[1] * wrong;
                    }
                }
            }
        }
    }
}

/// The place where two circles meet, or are nearest to each other, near to `p`.
fn both(a: &Circle, b: &Circle, p: Point) -> Point {
    let far = distance(a.centre, b.centre).max(1e-9);
    let way = minus(b.centre, a.centre).map(|v| v / far);
    let along = (a.radius.powi(2) - b.radius.powi(2) + far * far) / (2.0 * far);
    let up = (a.radius.powi(2) - along * along).max(0.0).sqrt();
    // Smoothly: right on the first circle.
    let along = if up == 0.0 {
        a.radius * along.signum()
    } else {
        along
    };
    let at = |s: f64| {
        [
            a.centre[0] + way[0] * along - way[1] * s * up,
            a.centre[1] + way[1] * along + way[0] * s * up,
        ]
    };
    let (q, r) = (at(1.0), at(-1.0));
    if distance(q, p) < distance(r, p) {
        q
    } else {
        r
    }
}

/// Where a circle and a line meet near `p`; where they only touch, the foot of the middle.
fn touch(c: &Circle, s: &Stroke, p: Point) -> Point {
    let line = [s.a, s.b];
    let d = middle_off(c, s);
    let smooth = (d.abs() - c.radius).abs() < 1e-3 * c.radius;
    if let Some(q) = on_circle(c, line, p).filter(|_| !smooth) {
        return q;
    }
    let (at, way) = (minus(c.centre, s.a), s.way());
    let along = dot(at, way);
    let foot = [0, 1].map(|k| s.a[k] + along * way[k]);
    match level(s) {
        Some(0) => [foot[0], s.a[1]],
        Some(_) => [s.a[0], foot[1]],
        None => foot,
    }
}

pub fn joined(found: &mut Found, slack: &Slack) {
    let ends: Vec<[Option<Met>; 2]> = (0..found.bows.len())
        .map(|k| {
            let b = &found.bows[k];
            if b.is_whole() {
                return [None, None];
            }
            [0.0, 1.0].map(|s| met(found, k, b.at(s), slack))
        })
        .collect();
    let rules = rules_of(found, &ends, slack);
    settle(found, &rules);
    for (k, mets) in ends.iter().enumerate() {
        for (first, m) in [(true, mets[0]), (false, mets[1])] {
            let Some(m) = m else { continue };
            let b = &found.bows[k];
            let p = b.at(if first { 0.0 } else { 1.0 });
            let q = match m {
                Met::Line((i, _)) | Met::Side(i) => touch(&b.circle, &found.strokes[i], p),
                Met::Round(i) => both(&b.circle, &found.bows[i].circle, p),
            };
            // A line that only touches it gives no good place far away.
            if distance(p, q) > (6.0 * slack.end).max(0.3 * b.circle.radius) {
                continue;
            }
            if let Met::Line((i, start)) = m {
                let s = &mut found.strokes[i];
                if super::lines::alike(s.weight, b.weight) {
                    if start {
                        s.a = q;
                    } else {
                        s.b = q;
                    }
                }
            }
            let b = &mut found.bows[k];
            let angle = b.circle.angle(q);
            let old = if first { b.from } else { b.from + b.sweep };
            let near = angle + TAU * ((old - angle) / TAU).round();
            if first {
                let last = b.from + b.sweep;
                (b.from, b.sweep) = (near, last - near);
            } else {
                b.sweep = near - b.from;
            }
        }
    }
}
