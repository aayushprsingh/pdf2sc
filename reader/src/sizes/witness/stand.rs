//! How well a number stands at a place, by the paper alone: in the gap or over the line, beside one arrow of a narrow place, at the
//! end of a leader or of a bent line, or only in the neighbourhood.
//! Provenance: original code; where a number stands is common practice on drawings.

use super::super::geometry::{box_of, cross, dot, minus, unit};
use super::{Claim, Sort, Span, Way};
use crate::shapes::{Point, distance};
use std::collections::BTreeMap;

/// From here on a number does not stand at the place, only near it: then its length has to say that it belongs there.
pub const FAR: f64 = 1.2;
/// Heights of the letters: how far away a number is still in the neighbourhood.
const REACH: f64 = 5.0;

#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub span: usize,
    pub cost: f64,
    pub turned_well: bool,
}

/// How far a point is from the box of a number, in heights of its letters.
fn gap_to(c: &Claim, p: Point) -> f64 {
    let way = c.along();
    let [x0, y0, x1, y1] = c.row(way);
    let up = unit(minus(c.corners[3], c.corners[0]));
    let (x, y) = (dot(p, way), dot(p, up));
    let out = |a: f64, b: f64, v: f64| (a - v).max(v - b).max(0.0);
    out(x0, x1, x).hypot(out(y0, y1, y)) / c.em()
}

/// At the free end of a line that leads to it, or over the last piece of that line, as over a shoulder.
fn at_end(c: &Claim, path: &[Point]) -> Option<f64> {
    let [.., before, end] = path else { return None };
    let em = c.em();
    let near = gap_to(c, *end);
    let way = c.along();
    let up = unit(minus(c.corners[3], c.corners[0]));
    let [x0, y0, x1, y1] = c.row(way);
    let (e, b) = (
        [dot(*end, way), dot(*end, up)],
        [dot(*before, way), dot(*before, up)],
    );
    let flat = (e[1] - b[1]).abs() < 0.3;
    let covers = e[0].min(b[0]) < x0 + 0.8 * em && e[0].max(b[0]) > x1 - 0.8 * em;
    let under = y0 - e[1];
    if flat && covers && under > -0.3 * em && under < 0.9 * em {
        return Some(0.15 + 0.3 * under.abs() / em);
    }
    if near < 1.2 {
        // At the height of its letters, not over or under it.
        let level = e[1] > y0 - 0.2 * em && e[1] < y1 + 0.2 * em;
        return Some(0.2 + 0.4 * near + if level { 0.0 } else { 0.2 });
    }
    None
}

/// At a dimension line. `t` runs along it from the first tip, `h` across it.
fn at_line(c: &Claim, s: &Span) -> Option<f64> {
    let em = c.em();
    let way = unit(minus(s.to, s.from));
    let long = distance(s.from, s.to);
    let on = c.corners.map(|p| {
        let d = minus(p, s.from);
        [dot(d, way), cross(way, d)]
    });
    let [t0, h0, t1, h1] = box_of(&on);
    let away = if h0 <= 0.0 && h1 >= 0.0 {
        0.0
    } else {
        h0.abs().min(h1.abs()) / em
    };
    let centre = ((h0 + h1) / 2.0).abs() / em;
    let (low, high) = (-s.tails[0], long + s.tails[1]);
    let is_wide = !matches!(s.way, Way::Outside);
    // Between the two tips, on the line or beside it.
    if t0 > -0.5 * em && t1 < long + 0.5 * em && away < 1.1 {
        let middle = ((t0 + t1) / 2.0 - long / 2.0).abs() / long.max(em);
        return Some(0.05 + 0.4 * away + 0.1 * centre.min(1.0) + 0.1 * middle);
    }
    // Wider than its narrow place, but over the middle of it.
    let over = t0 < long && t1 > 0.0;
    if over && away < 1.1 && (t0 + t1) / 2.0 > -0.2 * em && (t0 + t1) / 2.0 < long + 0.2 * em {
        return Some(if is_wide { 0.35 } else { 0.25 } + 0.4 * away);
    }
    // Behind the end of a tail, at its height.
    let behind = (t0 - high).abs().min((low - t1).abs()) / em;
    if behind < 1.3 && centre < 0.9 {
        return Some(if is_wide { 0.3 } else { 0.15 } + 0.3 * behind);
    }
    // Over a tail, beside one arrow.
    let beyond =
        (t0 > long - 0.6 * em && t1 < high + 0.8 * em) || (t1 < 0.6 * em && t0 > low - 0.8 * em);
    if beyond && away < 1.1 {
        return Some(if is_wide { 0.45 } else { 0.2 } + 0.4 * away);
    }
    let bent = s.arms.iter().filter_map(|a| at_end(c, a));
    if let Some(cost) = bent.min_by(f64::total_cmp) {
        return Some(0.25 + cost);
    }
    // Only near: how far from the line, with its tails.
    let out = (low - t1).max(t0 - high).max(0.0) / em;
    let far = out.hypot(away);
    (far < REACH).then_some(FAR + 0.15 * far)
}

fn at_angle(c: &Claim, s: &Span) -> Option<f64> {
    let [centre, top] = s.arms.first()?[..] else {
        return None;
    };
    let em = c.em();
    let own = [0, 1].map(|i| (c.corners[0][i] + c.corners[2][i]) / 2.0);
    let radius = distance(centre, top);
    let off = (distance(own, centre) - radius).abs() / em;
    let side = dot(unit(minus(own, centre)), unit(minus(top, centre)));
    let half = (s.angle? / 2.0).to_radians().cos();
    let near = gap_to(c, s.from).min(gap_to(c, s.to));
    let within = side > half - 0.02;
    match off {
        _ if off < 1.6 && within => Some(0.1 + 0.2 * off),
        _ if off < 2.5 && near < 4.0 => Some(0.5 + 0.1 * near),
        _ => None,
    }
}

fn one(c: &Claim, s: &Span) -> Option<f64> {
    if (c.sort == Sort::Angle) != (s.way == Way::Angle) {
        return None;
    }
    match s.way {
        Way::Angle => at_angle(c, s),
        Way::Leader => {
            let all = s.arms.iter().filter_map(|a| at_end(c, a));
            let least = all.min_by(f64::total_cmp)?;
            // A number without a sign seldom stands at a leader.
            Some(least + if c.sort.is_led() { 0.0 } else { 0.5 })
        }
        _ if matches!(c.sort, Sort::Radius | Sort::Thread | Sort::Depth) => {
            // The arrow of a radius can point at a second one by chance.
            at_line(c, s).filter(|x| *x < FAR).map(|x| x + 0.6)
        }
        _ => {
            let more = match (s.way, s.through) {
                (Way::Between, _) => 0.3,
                (_, true) => 0.4,
                _ => 0.0,
            };
            let bare = s.bare && s.way == Way::Outside;
            at_line(c, s).map(|x| x + more + if bare { 0.3 } else { 0.0 })
        }
    }
}

/// Of each number the places at which it stands, the best first.
pub fn all(claims: &[Claim], spans: &[Span]) -> Vec<Vec<Stand>> {
    // A callout stands at its leader with one of its rows; the others have the same place.
    let mut leads: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let mut out: Vec<Vec<Stand>> = Vec::new();
    for c in claims {
        let (along_it, own) = (c.along(), spans.iter().enumerate());
        let own = own.filter_map(|(n, s)| {
            let cost = one(c, s)?;
            let way = unit(minus(s.to, s.from));
            let is_line = !matches!(s.way, Way::Leader | Way::Angle);
            let level = along_it[1].abs() < 0.02;
            let turned_well = !is_line || level || cross(way, along_it).abs() < 0.05;
            let cost = cost + if turned_well { 0.0 } else { 0.35 };
            Some(Stand {
                span: n,
                cost,
                turned_well,
            })
        });
        let own: Vec<Stand> = own.collect();
        for s in own.iter().filter(|s| spans[s.span].way == Way::Leader) {
            let least = leads.entry((c.block, s.span)).or_insert(s.cost);
            *least = least.min(s.cost);
        }
        out.push(own);
    }
    for (c, own) in claims.iter().zip(&mut out) {
        let has_own = own.iter().any(|s| s.cost < 0.6);
        let rows = leads.range((c.block, 0)..(c.block + 1, 0));
        for ((_, span), cost) in rows.filter(|_| !has_own && c.sort != Sort::Angle) {
            let known = own.iter_mut().find(|s| s.span == *span);
            let cost = cost + 0.2;
            match known {
                Some(s) => s.cost = s.cost.min(cost),
                None => own.push(Stand {
                    span: *span,
                    cost,
                    turned_well: true,
                }),
            }
        }
        own.sort_by(|a, b| a.cost.total_cmp(&b.cost));
    }
    out
}
